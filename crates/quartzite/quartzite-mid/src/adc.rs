//! The triggered converter takes of a program (quartzite 5.1a rule 8): what startup writes for each
//! taken converter, and the report line of each.

use quartzite_front::{AdcTake, FactDb, FieldRef, Items, LetValue};
use quartzite_lir::Symbol;

use crate::rt::{AdcIn, internal};
use crate::types::MidFailure;

/// Every converter take, in source order.
fn takes(items: &Items) -> impl Iterator<Item = &AdcTake> {
    items.lets.iter().filter_map(|l| match &l.value {
        LetValue::AdcTake(t) => Some(t),
        _ => None,
    })
}

/// The register of `block` that holds `field`.
fn home(facts: &FactDb, block: &Symbol, field: &Symbol) -> Option<Symbol> {
    facts.register_of(block, field).map(|r| r.name.clone())
}

/// The startup input of each converter take.
///
/// The route's selector fields split by where they live: those in a register of the converter's
/// block (`EXTSEL`, `EXTEN`) are the arguments of its `start_triggered` sequence, in the order the
/// route states them; the rest are in the trigger timer's block (`MMS`) and are written before the
/// converter starts.
pub(crate) fn converters(items: &Items, facts: &FactDb) -> Result<Vec<AdcIn>, MidFailure> {
    takes(items)
        .map(|t| {
            let block_of = |p: &Symbol| {
                facts
                    .peripheral(p)
                    .map(|p| p.block.clone())
                    .ok_or_else(|| internal(format!("a taken peripheral `{p}` without a row")))
            };
            let (conv, timer) = (block_of(&t.converter)?, block_of(&t.trigger.0)?);
            let sample = facts
                .sample(&conv)
                .ok_or_else(|| internal("a converter take without a `sample` record"))?;
            let (mut start, mut at_timer) = (Vec::new(), Vec::new());
            for (name, code) in &t.select {
                if home(facts, &conv, name).is_some() {
                    start.push(*code);
                } else if let Some(reg) = home(facts, &timer, name) {
                    at_timer.push((
                        FieldRef {
                            peripheral: t.trigger.0.clone(),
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
            Ok(AdcIn {
                converter: t.converter.clone(),
                sample: (
                    FieldRef {
                        peripheral: t.converter.clone(),
                        reg: sample.field.0.clone(),
                        field: Some(sample.field.1.clone()),
                    },
                    t.sample_code,
                ),
                start,
                at_timer,
            })
        })
        .collect()
}

macro_rules! seconds {
    ($x:expr) => {
        $x.to_shortest_decimal()
            .unwrap_or_else(|_| $x.to_canonical())
    };
}

/// One line per converter take: the route, the offset, the sample time and its field code, and
/// the time one conversion takes (rule 8).
pub(crate) fn report(items: &Items) -> Vec<String> {
    takes(items)
        .map(|t| {
            format!(
                "adc {}: trigger {}.{}, offset {} s, sample time {} s (code {}), conversion {} s",
                t.converter,
                t.trigger.0,
                t.trigger.1,
                seconds!(t.offset_s),
                seconds!(t.sample_s),
                t.sample_code,
                seconds!(t.t_conv_s),
            )
        })
        .collect()
}
