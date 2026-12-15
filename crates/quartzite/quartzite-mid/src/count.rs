//! The encoder counts of a program (quartzite 12.1): what startup writes for each counted timer,
//! and the report line of each.

use quartzite_front::{CountTake, Items, LetValue};

use crate::rt::CountIn;

/// Every encoder count, in source order.
fn takes(items: &Items) -> impl Iterator<Item = &CountTake> {
    items.lets.iter().filter_map(|l| match &l.value {
        LetValue::Count(c) => Some(c),
        _ => None,
    })
}

/// The startup input of each encoder count.
pub(crate) fn counters(items: &Items) -> Vec<CountIn> {
    takes(items)
        .map(|c| CountIn {
            timer: c.timer.clone(),
            reload: c.reload,
            pins: c.pins.to_vec(),
        })
        .collect()
}

/// One line per count: the timer and its pins, the reload and the angle's exactness. A reading is
/// `(count * 2^16) /~ per_rev`: exact when `per_rev` divides 2^16, else within half a unit (12.1).
pub(crate) fn report(items: &Items) -> Vec<String> {
    takes(items)
        .map(|c| {
            let exact = if 65_536 % c.per_rev == 0 {
                "angle exact"
            } else {
                "angle within half a unit"
            };
            format!(
                "count {}: encoder on {} and {}, {} counts per revolution, reload {}, {exact}",
                c.timer, c.pins[0].net, c.pins[1].net, c.per_rev, c.reload
            )
        })
        .collect()
}
