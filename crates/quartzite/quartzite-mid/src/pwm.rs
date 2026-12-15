//! The PWM takes of a program (quartzite 5.1a): what startup writes for each taken timer, and the
//! report line of each (rule 1).

use std::fmt::Write as _;

use quartzite_front::{FactDb, FieldRef, Items, LetValue, PwmChannel, PwmPin, PwmTake, TimeCap};

use crate::rt::{PwmChannelIn, PwmIn, PwmPinIn, internal};
use crate::types::MidFailure;

/// Every timer take, in source order, with the channel takes on it.
fn takes(items: &Items) -> impl Iterator<Item = (&PwmTake, Vec<&PwmChannel>)> {
    items.lets.iter().filter_map(|l| match &l.value {
        LetValue::PwmTimer(t) => {
            let channels = items
                .lets
                .iter()
                .filter_map(|c| match &c.value {
                    LetValue::PwmChannel(c) if c.timer == t.timer => Some(c),
                    _ => None,
                })
                .collect();
            Some((t, channels))
        }
        _ => None,
    })
}

fn pin(p: &PwmPin) -> PwmPinIn {
    PwmPinIn {
        port: p.port.clone(),
        bit: p.bit,
        af: p.af,
    }
}

/// The startup input of each timer take.
pub(crate) fn timers(items: &Items, facts: &FactDb) -> Result<Vec<PwmIn>, MidFailure> {
    takes(items)
        .map(|(t, channels)| {
            // One dead-time field serves every channel; the front end admits one code.
            let code = channels.iter().find_map(|c| c.dead).map(|d| d.0);
            let dead = match code {
                None => None,
                Some(code) => {
                    let p = facts
                        .peripheral(&t.timer)
                        .ok_or_else(|| internal("a taken timer without a peripheral row"))?;
                    let d = facts
                        .dead_time(&p.block)
                        .ok_or_else(|| internal("a dead time without a `dead_time` record"))?;
                    Some((
                        FieldRef {
                            peripheral: t.timer.clone(),
                            reg: d.reg.clone(),
                            field: Some(d.field.clone()),
                        },
                        code,
                    ))
                }
            };
            Ok(PwmIn {
                timer: t.timer.clone(),
                center: t.center,
                brk: t.brk,
                psc: t.psc,
                arr: t.arr,
                rcr: t.rcr,
                dead,
                channels: channels
                    .iter()
                    .map(|c| PwmChannelIn {
                        channel: c.channel,
                        compare: c.compare,
                        out: pin(&c.out),
                        out_n: c.out_n.as_ref().map(pin),
                    })
                    .collect(),
            })
        })
        .collect()
}

/// One line per timer take: frequency, prescaler, reload, dead time, compare resolution and
/// whether `0%` and `100%` are held (rules 1 and 6).
pub(crate) fn report(items: &Items, facts: &FactDb) -> Vec<String> {
    takes(items)
        .map(|(t, channels)| {
            let count = if t.center { "center" } else { "edge" };
            let mut line = format!(
                "pwm {}: {} Hz {count}, prescaler {}, reload {}",
                t.timer,
                t.hz.to_canonical(),
                t.psc,
                t.arr
            );
            if let Some(c) = channels.iter().find(|c| c.dead_time.is_some()) {
                let s = c.dead_time.as_ref().map_or_else(String::new, |s| {
                    s.to_shortest_decimal().unwrap_or_else(|_| s.to_canonical())
                });
                let ticks = c.dead.map_or(0, |d| d.1);
                let _ = write!(line, ", dead time {s} s ({ticks} ticks)");
            }
            // 100% is a compare value above the reload, which a reload at the counter's maximum
            // does not leave (rule 6).
            let top = facts.peripheral(&t.timer).and_then(|p| {
                p.time_source.iter().find_map(|c| match c {
                    TimeCap::Counter { width } => Some((1u64 << (*width).min(63)) - 1),
                    _ => None,
                })
            });
            let full = top.is_none_or(|top| u64::from(t.arr) < top);
            let _ = write!(
                line,
                ", compare resolution 1/{}, {}",
                t.arr + u32::from(!t.center),
                if full {
                    "0% and 100% held"
                } else {
                    "100% not held"
                }
            );
            line
        })
        .collect()
}
