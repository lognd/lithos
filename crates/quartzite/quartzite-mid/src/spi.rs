//! The spi master takes of a program (quartzite 19.1): a take enables the peripheral clock and
//! nothing else, so startup needs no input of its own (the ledger row of the take brings the gate
//! in S4, N14-L478) and each take has a report line only.

use quartzite_front::{Items, LetValue};

/// One line per take: the peripheral and what is not built.
pub(crate) fn report(items: &Items) -> Vec<String> {
    items
        .lets
        .iter()
        .filter_map(|l| match &l.value {
            LetValue::Spi(s) => Some(format!(
                "spi {}: clock gate only (no bus parameter, pin or transfer path is built)",
                s.peripheral
            )),
            _ => None,
        })
        .collect()
}
