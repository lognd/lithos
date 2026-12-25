//! The serial port claims of a program (quartzite 19.1): what startup writes for each port, and the
//! report line of each. The port is initialised only: the transmit queue, the interrupts and every
//! use of the handle are not built (the transmit path is R4).

use quartzite_front::{Items, LetValue, UartParity, UsartTake};

use crate::rt::UsartIn;

/// Every serial port claim, in source order.
fn takes(items: &Items) -> Vec<&UsartTake> {
    let mut out = Vec::new();
    for l in &items.lets {
        if let LetValue::Usart(u) = &l.value {
            out.push(u);
        }
    }
    out
}

/// The startup input of each serial port claim.
pub(crate) fn ports(items: &Items) -> Vec<UsartIn> {
    takes(items)
        .into_iter()
        .map(|u| UsartIn {
            peripheral: u.peripheral.clone(),
            brr: u.brr,
            data_bits: u.data_bits,
            parity: u.parity,
            stop_bits: u.stop_bits,
            pins: [&u.tx, &u.rx].into_iter().flatten().cloned().collect(),
        })
        .collect()
}

/// One line per port: the peripheral, its frame, the divisor and the baud it gives.
pub(crate) fn report(items: &Items) -> Vec<String> {
    takes(items)
        .into_iter()
        .map(|u| {
            let parity = match u.parity {
                UartParity::None => 'n',
                UartParity::Even => 'e',
                UartParity::Odd => 'o',
            };
            format!(
                "usart {}: {}{parity}{}, baud {} asked, {} given (brr {}), tx_queue {} (not allocated: the transmit path is not built)",
                u.peripheral, u.data_bits, u.stop_bits, u.baud, u.actual_baud, u.brr, u.tx_queue
            )
        })
        .collect()
}
