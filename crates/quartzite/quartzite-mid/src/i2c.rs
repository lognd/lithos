//! The I2C master claims of a program (quartzite 19.1, N14-L471 follow-up): what startup writes for
//! each bus (the `TIMINGR` word of the chip-data row, the filters, then the enable) and the report
//! line of each. The bus is initialised only: the pins, the transfer path and every use of the
//! handle are not built.

use quartzite_front::{I2cTake, Items, LetValue};

use crate::rt::I2cIn;

// frob:accept DUP004 because="i2c and usart startup reports each filter their own take type; same shape, different types"
/// Every I2C master claim, in source order.
fn takes(items: &Items) -> Vec<&I2cTake> {
    let mut out = Vec::new();
    for l in &items.lets {
        if let LetValue::I2c(t) = &l.value {
            out.push(t);
        }
    }
    out
}

/// The startup input of each I2C master claim.
pub(crate) fn ports(items: &Items) -> Vec<I2cIn> {
    takes(items)
        .into_iter()
        .map(|t| I2cIn {
            peripheral: t.peripheral.clone(),
            timingr: t.timingr,
            anfoff: t.anfoff,
            dnf: t.dnf,
        })
        .collect()
}

/// One line per bus: the peripheral, the speed and the word its table row gives.
pub(crate) fn report(items: &Items) -> Vec<String> {
    takes(items)
        .into_iter()
        .map(|t| {
            format!(
                "i2c {}: {} Hz at a {} Hz kernel clock, timingr {:#010x} (row {}; anfoff {}, dnf {}; no pin or transfer path is built)",
                t.peripheral, t.speed_hz, t.kernel_hz, t.timingr, t.row, t.anfoff, t.dnf
            )
        })
        .collect()
}
