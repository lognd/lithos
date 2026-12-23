//! E10 on an I2C bus (cuprite 7.5, decisions N14-L909, N14-L910): `C51001 bus_conflict`.
//!
//! A bus is the `i2cN` of the `as i2cN.<role>` members of a controller; its targets are the chip
//! parts on its nets, other than the controller, whose facet has `i2c_target`. The 7-bit address
//! of a target is `addr` plus the weight of each `strap` pin held high.
//!
//! A strap pin is held high when it sits on a rail, or on a net whose other member is a resistor
//! pin whose far pin is on a rail; low on a ground reference the same way. A pin held by neither,
//! or by both, is `unproved: missing_fact <part>.<pin>` and its target is not compared. Two
//! targets with one address are refused at the later one.

use std::collections::BTreeSet;

use cuprite_front::{Board, Facet, Failure, Pos};

use crate::netlist::Pins;
use crate::spi_mode::{bus_parts, buses};

/// One target whose address is known.
struct Target {
    part: String,
    addr: u32,
}

/// Whether `part.pin` is a member of a rail (`Some(true)`) or of a ground reference
/// (`Some(false)`).
fn direct(board: &Board, part: &str, pin: &str) -> Option<bool> {
    let is = |m: &cuprite_front::Member| m.part == part && m.pin == pin;
    if board.rails.iter().any(|r| r.pins().any(is)) {
        return Some(true);
    }
    let low = board
        .refs
        .iter()
        .any(|r| r.kind == "ground" && r.members.iter().any(is));
    low.then_some(false)
}

/// The level a pin is held at: directly, or through the resistors on its net.
fn level(board: &Board, part: &str, pin: &str) -> Option<bool> {
    if let Some(l) = direct(board, part, pin) {
        return Some(l);
    }
    let net = board
        .nets
        .iter()
        .find(|n| n.members.iter().any(|m| m.part == part && m.pin == pin))?;
    let held: BTreeSet<bool> = net
        .members
        .iter()
        .filter(|m| m.part != part && (m.pin == "p1" || m.pin == "p2"))
        .filter_map(|m| direct(board, &m.part, if m.pin == "p1" { "p2" } else { "p1" }))
        .collect();
    match held.iter().collect::<Vec<_>>().as_slice() {
        [one] => Some(**one),
        _ => None,
    }
}

/// Where a refusal of `part` is written: the name of its first strap net, else the part.
fn site(board: &Board, part: &cuprite_front::Part, facet: &Facet) -> Pos {
    let strap = |pin: &str| {
        facet
            .i2c_target
            .as_ref()
            .is_some_and(|t| t.strap.contains_key(pin))
    };
    board
        .nets
        .iter()
        .find(|n| {
            n.members
                .iter()
                .any(|m| m.part == part.name && strap(&m.pin))
        })
        .map_or_else(|| part.name_at.clone(), |n| n.name_at.clone())
}

/// Read every I2C bus of the board.
///
/// # Errors
/// `C51001 bus_conflict` at the later of two targets with one address.
pub(crate) fn check_i2c_addresses(board: &Board, pins: &Pins) -> Result<Vec<String>, Failure> {
    let mut unproved: Vec<String> = Vec::new();
    for (bus, (nets, ctl)) in buses(board, "i2c") {
        let mut known: Vec<Target> = Vec::new();
        for (part, facet) in bus_parts(board, pins, &nets, &ctl) {
            let Some(t) = &facet.i2c_target else {
                continue;
            };
            let mut addr = t.addr;
            let mut proved = true;
            for (pin, weight) in &t.strap {
                match level(board, &part.name, pin) {
                    Some(true) => addr += weight,
                    Some(false) => {}
                    None => {
                        proved = false;
                        let fact = format!("unproved: missing_fact {}.{pin}", part.name);
                        if !unproved.contains(&fact) {
                            unproved.push(fact);
                        }
                    }
                }
            }
            if !proved {
                continue;
            }
            if let Some(a) = known.iter().find(|a| a.addr == addr) {
                return Err(Failure::user(
                    "C51001",
                    &site(board, part, facet),
                    &[
                        ("bus", &bus),
                        ("addr", &format!("{addr:#04x}")),
                        ("a", &a.part),
                        ("b", &part.name),
                    ],
                ));
            }
            known.push(Target {
                part: part.name.clone(),
                addr,
            });
        }
    }
    Ok(unproved)
}
