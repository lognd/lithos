//! E10 on an SPI bus (cuprite 7.5, decision N14-L921): `C51003 bus_mode_mismatch`.
//!
//! A bus is the `spiN` of the `as spiN.<role>` members of a controller. Its targets are the
//! chip parts (class `ic`, `mcu`, `fpga`, `adc`, `sensor`, `gate_driver`) on its nets other than
//! the controller. `spi.mode` of a facet is the mode or the list of modes a target accepts; the
//! controller states none and is not counted.
//!
//! - A bus whose targets share one mode is proved.
//! - A target with no `spi.mode` is `unproved: missing_fact <part>.spi.mode`.
//! - Where the targets share no one mode, a target with no `spi.cs` (or whose select pin is on
//!   no net) is `unproved: missing_fact <part>.spi.cs`; the pairs of targets whose selects are
//!   known are read: no common mode on one select net is refused, on distinct selects
//!   `join:E10_spi_mode` is named once in `board.skipped` (the program that owns the bus
//!   reconfigures the controller per part, quartzite 12.4).

use std::collections::{BTreeMap, BTreeSet};

use cuprite_front::{Board, Facet, Failure, Part, Pos};

use crate::netlist::Pins;

/// The name E10 leaves in the `not checked` line for two targets on distinct selects that share
/// no mode.
pub(crate) const JOIN: &str = "join:E10_spi_mode";

/// Classes a target of an SPI bus can be.
const TARGETS: [&str; 6] = ["ic", "mcu", "fpga", "adc", "sensor", "gate_driver"];

/// One target of a bus.
struct Target {
    part: String,
    at: Pos,
    modes: Vec<u8>,
    /// The select net, `None` when the facet names no `cs` or the pin is on no net.
    select: Option<String>,
}

/// The select net of `part.cs` (`spi.cs` of the facet), if both exist.
fn select_net(board: &Board, part: &str, cs: &str) -> Option<String> {
    if cs.is_empty() {
        return None;
    }
    board
        .nets
        .iter()
        .find(|n| n.members.iter().any(|m| m.part == part && m.pin == cs))
        .map(|n| n.name.clone())
}

/// The controllers of a board by bus: `<prefix>N` (`spi1`, `i2c2`) to the nets that carry a
/// member `as <prefix>N.<role>` and the parts that state it.
pub(crate) fn buses(
    board: &Board,
    prefix: &str,
) -> BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> {
    let mut out: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)> = BTreeMap::new();
    for net in &board.nets {
        for m in &net.members {
            let Some(bus) = m.function.as_deref().and_then(|f| f.split_once('.')) else {
                continue;
            };
            if bus.0.starts_with(prefix) && bus.0.len() > prefix.len() {
                let e = out.entry(bus.0.to_owned()).or_default();
                e.0.insert(net.name.clone());
                e.1.insert(m.part.clone());
            }
        }
    }
    out
}

/// The chip parts on the nets of one bus other than its controllers, in board order, with their
/// facets.
pub(crate) fn bus_parts<'a>(
    board: &'a Board,
    pins: &'a Pins,
    nets: &BTreeSet<String>,
    ctl: &BTreeSet<String>,
) -> Vec<(&'a Part, &'a Facet)> {
    let mut on_bus: BTreeSet<&str> = BTreeSet::new();
    for net in board.nets.iter().filter(|n| nets.contains(&n.name)) {
        for m in &net.members {
            on_bus.insert(m.part.as_str());
        }
    }
    let mut out = Vec::new();
    for part in &board.parts {
        let name = part.name.as_str();
        if !on_bus.contains(name) || ctl.contains(name) {
            continue;
        }
        let Some(r) = pins.parts.get(name) else {
            continue;
        };
        if TARGETS.contains(&r.facet.class.as_str()) {
            out.push((part, &*r.facet));
        }
    }
    out
}

/// The targets of one bus, in board order of their parts.
fn targets(
    board: &Board,
    pins: &Pins,
    nets: &BTreeSet<String>,
    ctl: &BTreeSet<String>,
) -> Vec<Target> {
    bus_parts(board, pins, nets, ctl)
        .into_iter()
        .map(|(part, facet)| Target {
            part: part.name.clone(),
            at: part.name_at.clone(),
            modes: facet.spi.modes.clone(),
            select: select_net(board, &part.name, &facet.spi.cs),
        })
        .collect()
}

fn common(a: &[u8], b: &[u8]) -> bool {
    a.iter().any(|m| b.contains(m))
}

/// Whether one mode is in the list of every target.
fn all_common(ts: &[&Target]) -> bool {
    (0..=3_u8).any(|m| ts.iter().all(|t| t.modes.contains(&m)))
}

/// Read every SPI bus of the board.
///
/// # Errors
/// `C51003 bus_mode_mismatch` at the name of the later of two targets on one select net that
/// share no mode.
pub(crate) fn check_spi_modes(board: &mut Board, pins: &Pins) -> Result<Vec<String>, Failure> {
    let mut unproved: Vec<String> = Vec::new();
    let mut join = false;
    let note = |fact: String, into: &mut Vec<String>| {
        if !into.contains(&fact) {
            into.push(fact);
        }
    };
    for (bus, (nets, ctl)) in buses(board, "spi") {
        let all = targets(board, pins, &nets, &ctl);
        for t in all.iter().filter(|t| t.modes.is_empty()) {
            note(
                format!("unproved: missing_fact {}.spi.mode", t.part),
                &mut unproved,
            );
        }
        let moded: Vec<&Target> = all.iter().filter(|t| !t.modes.is_empty()).collect();
        if all_common(&moded) {
            continue;
        }
        for t in moded.iter().filter(|t| t.select.is_none()) {
            note(
                format!("unproved: missing_fact {}.spi.cs", t.part),
                &mut unproved,
            );
        }
        for (j, b) in moded.iter().enumerate() {
            for a in &moded[..j] {
                let (Some(sa), Some(sb)) = (&a.select, &b.select) else {
                    continue;
                };
                if common(&a.modes, &b.modes) {
                    continue;
                }
                if sa == sb {
                    return Err(Failure::user(
                        "C51003",
                        &b.at,
                        &[("bus", &bus), ("a", &a.part), ("b", &b.part)],
                    ));
                }
                join = true;
            }
        }
    }
    if join {
        board.skipped.push(JOIN.to_owned());
    }
    Ok(unproved)
}
