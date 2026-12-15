//! The PWM takes of a program (quartzite 5.1a): what startup writes for each taken timer, and the
//! report line of each (rule 1).

use quartzite_front::{
    FactDb, FieldRef, Items, LetValue, PwmChannel, PwmTake, RunArg, Stmt, TimeCap,
};

use crate::rt::{PwmChannelIn, PwmIn, internal};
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
                        out: c.out.clone(),
                        out_n: c.out_n.clone(),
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
                line = format!("{line}, dead time {s} s ({ticks} ticks)");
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
            let steps = t.arr + u32::from(!t.center);
            let held = if full {
                "0% and 100% held"
            } else {
                "100% not held"
            };
            let line = format!("{line}, compare resolution 1/{steps}, {held}");
            // A written duty whose on time is at or below one dead time gives no `out` pulse; one
            // whose off time is at or below it, no `out_n` pulse (D15 item 5). A centre count has
            // two ticks to a compare count.
            match channels.iter().find_map(|c| c.dead) {
                Some((_, ticks)) => {
                    let lost = if t.center { ticks / 2 } else { ticks };
                    format!(
                        "{line}, no out pulse at or below {lost} counts, \
                         no out_n pulse at or above {} counts",
                        t.arr.saturating_sub(lost)
                    )
                }
                None => line,
            }
        })
        .collect()
}

/// The `duty` statements of `body`, nested ones included.
fn duties(body: &[Stmt]) -> Vec<&Stmt> {
    let mut out = Vec::new();
    for s in body {
        match s {
            Stmt::Duty { .. } => out.push(s),
            Stmt::If { then, els, .. } => {
                out.extend(duties(then));
                out.extend(duties(els));
            }
            _ => {}
        }
    }
    out
}

/// One line per committed write site (D15 item 7): the channels written, the event, how many
/// stores, and whether the writer is in phase with the event. A task released by an `every` run is
/// not in phase; a store lands at the next update, at most one update period after it.
pub(crate) fn commit_report(items: &Items) -> Vec<String> {
    let mut lines = Vec::new();
    for run in &items.runs {
        let Some(task) = items.tasks.iter().find(|t| t.name == run.task) else {
            continue;
        };
        for d in duties(&task.body) {
            let Stmt::Duty {
                param,
                timer,
                event,
                ..
            } = d
            else {
                continue;
            };
            let (Some(p), Some(RunArg::Handle(h))) = (
                task.params.get(*param as usize),
                run.args.get(*param as usize),
            ) else {
                continue;
            };
            let value = |n: &regolith_diag::Symbol| {
                items.lets.iter().find(|l| &l.name == n).map(|l| &l.value)
            };
            let names = match value(h) {
                Some(LetValue::PwmChannel(_)) => vec![h.clone()],
                Some(LetValue::Pwm3(g)) => g.channels.to_vec(),
                _ => continue,
            };
            let mut chans = Vec::new();
            let mut period = None;
            for n in &names {
                if let Some(LetValue::PwmChannel(c)) = value(n) {
                    chans.push(c.channel.to_string());
                    period = items.lets.iter().find_map(|l| match &l.value {
                        LetValue::PwmTimer(t) if t.timer == c.timer => {
                            // 1 / hz, without a numeric import: hz / hz is one.
                            t.hz.checked_div(&t.hz)
                                .and_then(|one| one.checked_div(&t.hz))
                                .ok()
                        }
                        _ => None,
                    });
                }
            }
            let every = period.as_ref().map_or_else(String::new, |x| {
                let s = x.to_shortest_decimal().unwrap_or_else(|_| x.to_canonical());
                format!(" every {s} s")
            });
            let n = chans.len();
            let stores = if n == 1 { "1 store" } else { "stores" };
            let stores = if n == 1 {
                stores.to_owned()
            } else {
                format!("{n} {stores}")
            };
            let lands = period.as_ref().map_or_else(String::new, |x| {
                let s = x.to_shortest_decimal().unwrap_or_else(|_| x.to_canonical());
                format!(", lands at most {s} s after the store")
            });
            lines.push(format!(
                "commit {}: {}.duty -> {}.ch({}) at {timer}.{event}{every}, {stores}, \
                 not in phase (`every` run), no masked section{lands}",
                task.name,
                p.name,
                names
                    .first()
                    .and_then(|n| match value(n) {
                        Some(LetValue::PwmChannel(c)) => Some(c.timer.to_string()),
                        _ => None,
                    })
                    .unwrap_or_default(),
                chans.join(", "),
            ));
        }
    }
    lines
}
