//! The spi master claims of a program (quartzite 19.1, N14-L478 and its follow-up row). A claim with no
//! argument enables the peripheral clock and nothing else (the ledger row brings the gate in S4). A
//! take with `sck:` and `max:` also has its bus clocked in S4: `start_spi`, then `spi_cfg` with the
//! divisor the front chose. Each claim has a report line: what was requested, what is achieved and
//! what a reconfigure between two transactions costs.

use quartzite_front::{Items, LetValue, SpiBus};

use crate::rt::SpiIn;

/// The startup input of each SPI claim that clocks its bus.
pub(crate) fn ports(items: &Items) -> Vec<SpiIn> {
    items
        .lets
        .iter()
        .filter_map(|l| match &l.value {
            LetValue::Spi(s) => s.bus.as_ref().map(|b| SpiIn {
                peripheral: s.peripheral.clone(),
                div: b.field,
            }),
            _ => None,
        })
        .collect()
}

/// An exact frequency for the report: the decimal when it terminates, else the ratio.
fn hz(x: &regolith_num::Exact) -> String {
    x.to_shortest_decimal().unwrap_or_else(|_| x.to_canonical())
}

/// The achieved clock: one value, or the band when the kernel clock is one.
fn achieved(b: &SpiBus) -> String {
    if b.achieved_lo == b.achieved_hi {
        format!("{} Hz", hz(&b.achieved_hi))
    } else {
        format!("{} Hz to {} Hz", hz(&b.achieved_lo), hz(&b.achieved_hi))
    }
}

/// One line per claim: the peripheral and what is built.
pub(crate) fn report(items: &Items) -> Vec<String> {
    items
        .lets
        .iter()
        .filter_map(|l| match &l.value {
            LetValue::Spi(s) => Some(match &s.bus {
                None => format!(
                    "spi {}: clock gate only (no bus parameter, pin or transfer path is built)",
                    s.peripheral
                ),
                Some(b) => format!(
                    "spi {}: sck requested {} Hz (part max {} Hz), divider {} (rounded up, never faster than requested), achieved {}; reconfigure cost: spi_cfg is {} register steps per change of part clocking, none at run time on this bus (one clocking; no pin, chip select or transfer path is built)",
                    s.peripheral,
                    hz(&b.requested),
                    hz(&b.max),
                    b.div,
                    achieved(b),
                    b.cfg_steps
                ),
            }),
            _ => None,
        })
        .collect()
}
