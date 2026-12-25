//! The triggered converter claims of a program (quartzite 5.1a rule 8): what startup writes for each
//! claimed converter, and the report line of each.

use quartzite_front::{AdcMode, AdcTake, FactDb, FieldRef, Items, LetValue, SenseTake};
use quartzite_lir::Symbol;

use crate::rt::{AdcArm, AdcIn, internal, unsupported};
use crate::types::MidFailure;

// frob:accept DUP004 because="takes filters the let list for one take variant; count.rs does the same for another variant, and a generic helper would need a variant projection; drop when frob ~ZQQAAW6 ships"
/// Every converter claim, in source order.
pub(crate) fn takes(items: &Items) -> impl Iterator<Item = &AdcTake> {
    items.lets.iter().filter_map(|l| match &l.value {
        LetValue::AdcTake(t) => Some(t),
        _ => None,
    })
}

/// The channel reads of `converter`, in source order.
fn senses<'i>(items: &'i Items, converter: &Symbol) -> Vec<&'i SenseTake> {
    items
        .lets
        .iter()
        .filter_map(|l| match &l.value {
            LetValue::Sense(s) if s.converter == *converter => Some(s),
            _ => None,
        })
        .collect()
}

/// The field `name` of the register `reg` of the converter `converter`.
fn field(converter: &Symbol, reg: &Symbol, name: &str) -> FieldRef {
    FieldRef {
        peripheral: converter.clone(),
        reg: reg.clone(),
        field: Some(Symbol::new(name)),
    }
}

/// The register of `block` that holds `field`.
fn home(facts: &FactDb, block: &Symbol, field: &Symbol) -> Option<Symbol> {
    facts.register_of(block, field).map(|r| r.name.clone())
}

/// The startup input of each converter claim.
///
/// The route's selector fields split by where they live: those in a register of the converter's
/// block (`EXTSEL`, `EXTEN`) are the arguments of its `start_triggered` sequence, in the order the
/// route states them; the rest are in the trigger timer's block (`MMS`) and are written before the
/// converter starts. A continuous claim has no route.
pub(crate) fn converters(items: &Items, facts: &FactDb) -> Result<Vec<AdcIn>, MidFailure> {
    takes(items)
        .map(|t| {
            let block_of = |p: &Symbol| {
                facts
                    .peripheral(p)
                    .map(|p| p.block.clone())
                    .ok_or_else(|| internal(format!("a taken peripheral `{p}` without a row")))
            };
            let conv = block_of(&t.converter)?;
            let sample = facts
                .sample(&conv)
                .ok_or_else(|| internal("a converter take without a `sample` record"))?;
            let arm = match &t.mode {
                AdcMode::Continuous => AdcArm::Continuous,
                AdcMode::Triggered {
                    trigger, select, ..
                } => {
                    let timer = block_of(&trigger.0)?;
                    let (mut start, mut at_timer) = (Vec::new(), Vec::new());
                    for (name, code) in select {
                        if home(facts, &conv, name).is_some() {
                            start.push(*code);
                        } else if let Some(reg) = home(facts, &timer, name) {
                            at_timer.push((
                                FieldRef {
                                    peripheral: trigger.0.clone(),
                                    reg,
                                    field: Some(name.clone()),
                                },
                                *code,
                            ));
                        } else {
                            return Err(internal(format!(
                                "route selector `{name}` is in neither `{conv}` nor `{timer}`"
                            )));
                        }
                    }
                    AdcArm::Triggered { start, at_timer }
                }
            };
            let channels = senses(items, &t.converter);
            let injected =
                matches!(t.mode, AdcMode::Triggered { .. }) && facts.results(&conv).is_some();
            let (sample, sequence) = if channels.is_empty() {
                let at = FieldRef {
                    peripheral: t.converter.clone(),
                    reg: sample.field.0.clone(),
                    field: Some(sample.field.1.clone()),
                };
                (vec![(at, t.sample_code)], Vec::new())
            } else {
                let group = Group {
                    converter: &t.converter,
                    block: &conv,
                    sample_reg: &sample.field.0,
                    injected,
                };
                channel_sequence(facts, &group, t, &channels)?
            };
            Ok(AdcIn {
                converter: t.converter.clone(),
                sample,
                sequence,
                arm,
            })
        })
        .collect()
}

/// The sample-time fields and the channel sequence of a converter.
type Channels = (Vec<(FieldRef, u32)>, Vec<(FieldRef, u64)>);

/// The converter a channel sequence is programmed on.
struct Group<'a> {
    converter: &'a Symbol,
    block: &'a Symbol,
    sample_reg: &'a Symbol,
    /// The injected group (`JSQ<n>`, `JL`; decision N14-Q290) and not the regular sequence.
    injected: bool,
}

/// The sample-time field of each channel and the sequence of a converter that reads `channels`:
/// place `i` holds the `i`-th channel read and the length field holds the count less one. A
/// triggered claim of a block with a `results` record runs the injected group (`JSQ<n>`, `JL`);
/// any other claim runs the regular sequence (`SQ<n>`, `L`). The sample time is the claim's, written
/// for every channel the converter reads.
fn channel_sequence(
    facts: &FactDb,
    group: &Group<'_>,
    take: &AdcTake,
    channels: &[&SenseTake],
) -> Result<Channels, MidFailure> {
    let (converter, block, sample_reg) = (group.converter, group.block, group.sample_reg);
    let (place_prefix, length) = if group.injected {
        ("JSQ", "JL")
    } else {
        ("SQ", "L")
    };
    let Some(seq) = home(facts, block, &Symbol::new(format!("{place_prefix}1"))) else {
        return Err(unsupported(format!(
            "converter `{converter}` has no `{place_prefix}1` sequence register in its facts"
        )));
    };
    if !group.injected && matches!(take.mode, AdcMode::Continuous) && channels.len() > 1 {
        return Err(unsupported(format!(
            "`{converter}` is free-running and reads more than one channel; a continuous take has one"
        )));
    }
    let mut sample = Vec::new();
    let mut sequence = Vec::new();
    for (place, c) in channels.iter().enumerate() {
        if c.channel > 9 {
            return Err(unsupported(format!(
                "`{converter}.ch({})`: the sample time of channels above 9 is in SMPR2",
                c.channel
            )));
        }
        sample.push((
            field(converter, sample_reg, &format!("SMP{}", c.channel)),
            take.sample_code,
        ));
        if place >= 4 {
            return Err(unsupported(format!(
                "`{converter}` reads more than four channels; only {seq} is programmed"
            )));
        }
        sequence.push((
            field(converter, &seq, &format!("{place_prefix}{}", place + 1)),
            u64::from(c.channel),
        ));
    }
    sequence.push((field(converter, &seq, length), channels.len() as u64 - 1));
    Ok((sample, sequence))
}

macro_rules! seconds {
    ($x:expr) => {
        $x.to_shortest_decimal()
            .unwrap_or_else(|_| $x.to_canonical())
    };
}

/// The register a channel read takes its counts from (decision N14-Q290): entry `i` of the
/// `triggered` list for the `i`-th channel of a triggered claim, the `continuous` field for a
/// free-running claim. `None` where the block states no `results` record or the list is shorter.
pub(crate) fn result_place(
    items: &Items,
    facts: &FactDb,
    sense: &SenseTake,
) -> Option<(Symbol, Option<Symbol>)> {
    let take = takes(items).find(|t| t.converter == sense.converter)?;
    let block = &facts.peripheral(&take.converter)?.block;
    let results = facts.results(block)?;
    match &take.mode {
        AdcMode::Continuous => Some((
            results.continuous.0.clone(),
            Some(results.continuous.1.clone()),
        )),
        AdcMode::Triggered { .. } => {
            let rank = senses(items, &sense.converter)
                .iter()
                .position(|s| s.channel == sense.channel)?;
            results.triggered.get(rank).map(|r| (r.clone(), None))
        }
    }
}

/// [`result_place`] as `JDR1` or `DR.RDATA`, for the report.
pub(crate) fn result_of(items: &Items, facts: &FactDb, sense: &SenseTake) -> Option<String> {
    let (reg, field) = result_place(items, facts, sense)?;
    Some(field.map_or_else(|| reg.to_string(), |f| format!("{reg}.{f}")))
}

/// One line per converter claim: how it starts, the sample time and its field code, and the time
/// one channel of a claim reads is at most `(k + 1) * t_conv - t_sample` old for a sequence of k
/// channels (rule 8).
pub(crate) fn report(items: &Items, facts: &FactDb) -> Vec<String> {
    let mut lines: Vec<String> = takes(items)
        .map(|t| {
            let times = format!(
                "sample time {} s (code {}), conversion {} s",
                seconds!(t.sample_s),
                t.sample_code,
                seconds!(t.t_conv_s),
            );
            match &t.mode {
                AdcMode::Triggered {
                    trigger, offset_s, ..
                } => format!(
                    "adc {}: trigger {}.{}, offset {} s, {times}",
                    t.converter,
                    trigger.0,
                    trigger.1,
                    seconds!(offset_s),
                ),
                AdcMode::Continuous => {
                    let k = senses(items, &t.converter).len().max(1);
                    let mut span = t.t_conv_s.clone();
                    let mut ok = true;
                    for _ in 0..k {
                        match span.checked_add(&t.t_conv_s) {
                            Ok(x) => span = x,
                            Err(_) => ok = false,
                        }
                    }
                    let age = span.checked_sub(&t.sample_s);
                    let age = match age {
                        Ok(a) if ok => seconds!(a),
                        _ => "unknown".to_owned(),
                    };
                    let noun = if k == 1 { "channel" } else { "channels" };
                    format!(
                        "adc {}: continuous, {times}, a read is at most {age} s old ({k} {noun})",
                        t.converter
                    )
                }
            }
        })
        .collect();
    for l in &items.lets {
        if let LetValue::Sense(c) = &l.value {
            let result = result_of(items, facts, c)
                .map(|r| format!(", result {r}"))
                .unwrap_or_default();
            lines.push(format!(
                "sense {}: {}.ch({}) on {}{result}, bandwidth {} Hz, alias margin {} dB",
                c.chain,
                c.converter,
                c.channel,
                c.pin,
                seconds!(c.bandwidth_hz),
                seconds!(c.alias_margin_db),
            ));
        }
    }
    lines
}
