//! E1 `C50101 unconnected_pin` (cuprite 7.5 E1, 7.3, 7.6, decisions N14-C82, N14-L505).
//!
//! Four obligations, read in this order; obligation 1 names every pin, 2, 3 and 4 the first:
//! 1. every pin of a declared part is in a `net`, `rail`, `ref` or `nc` list, or is a `dnc` pin
//!    (which floats), or is a `signal` pin covered by a `unused <part>: <disposition>;` line
//!    (legal on a part with an `af` table or of class `fpga`; never `power_in`, `ground`, `dnc`
//!    or strap pins, decision N14-C70);
//! 2. every required role of a board port is in a list or `nc` (a role the port leaves out of
//!    its `pins` is in none);
//! 3. every required role of every port of a module instance (`ch.din.sig`, the body is read) is
//!    in a list or `nc`;
//! 4. a hand-written `net` of one member is refused unless a `testpoint` names it.
//!
//! Fail closed: a pin whose `kind` the facet does not state is not covered by a disposition; a
//! port of a proto this table does not list is named in `skipped` as `unconnected_pin_roles`
//! and its roles are not read. Not read: a port of such a proto in a module (the instance
//! role stays `NotBuilt`), and the pin-list form of `unused`.

use std::collections::BTreeSet;

use cuprite_front::{Board, Failure, Pos};

use crate::netlist::Pins;

/// The required roles of a shipped proto (cuprite 7.6; the bracketed roles are optional).
pub(crate) fn required_roles(proto: &str) -> Option<&'static [&'static str]> {
    let family = |p: &str| proto == p || proto.starts_with(&format!("{p}."));
    Some(if family("Power.dc") {
        &["vin", "gnd"]
    } else if family("I2c") {
        &["sda", "scl", "gnd"]
    } else if family("Spi") {
        &["sck", "mosi", "cs", "miso", "gnd"]
    } else if family("Uart") {
        &["txd", "rxd", "gnd"]
    } else if family("Can") {
        &["can_h", "can_l"]
    } else if family("Usb.C") {
        &["vbus", "gnd", "cc1", "cc2"]
    } else if family("Usb") {
        &["vbus", "gnd", "dp", "dn"]
    } else if family("Motor.bldc") {
        &["u", "v", "w"]
    } else if family("OneShot") {
        &["fire", "rtn"]
    } else if family("Signal") {
        &["sig"]
    } else {
        return None;
    })
}

/// The optional roles of a shipped proto (cuprite 7.6): roles a port may leave out.
pub(crate) fn optional_roles(proto: &str) -> &'static [&'static str] {
    let family = |p: &str| proto == p || proto.starts_with(&format!("{p}."));
    if family("I2c") {
        &["shield"]
    } else if family("Uart") {
        &["rts", "cts"]
    } else if family("Can") {
        &["gnd", "shield"]
    } else if family("Usb.C") {
        &["dp", "dn", "sbu1", "sbu2", "shield"]
    } else if family("Usb") {
        &["id", "shield"]
    } else if family("Motor.bldc") {
        &["pe", "shield"]
    } else if family("OneShot") {
        &["shield"]
    } else if family("Signal") {
        &["gnd"]
    } else {
        &[]
    }
}

/// The refusal of pin `pin` of `part` (a pin, or a role of a port) at `at`.
fn unconnected(pin: &str, part: &str, net: &str, at: &Pos) -> Failure {
    let args = [
        ("pin", pin),
        ("part", part),
        ("role", pin),
        ("port", part),
        ("net", net),
    ];
    Failure::user("C50101", at, &args)
}

/// Whether a `unused <part>: <disposition>;` line covers `pin` of `part`.
fn covered(name: &str, pin: &str, board: &Board, pins: &Pins) -> bool {
    let named = board
        .unused
        .iter()
        .any(|u| matches!(u, cuprite_front::Unused::Mode { part, .. } if part == name));
    let Some(part) = pins.parts.get(name) else {
        return false;
    };
    let facet = &part.facet;
    let signal = facet.pin_attrs.get(pin).is_some_and(|a| a.kind == "signal");
    named && signal && (!facet.af.is_empty() || facet.class == "fpga")
}

/// Obligation 1: the pins of the declared parts.
fn check_parts(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let mut found = Vec::new();
    for decl in &board.parts {
        let names: Vec<String> = match decl.count {
            None => vec![decl.name.clone()],
            Some(n) => (0..n).map(|i| format!("{}[{i}]", decl.name)).collect(),
        };
        for name in names {
            let Some(part) = pins.parts.get(&name) else {
                continue;
            };
            for pin in &part.facet.pins {
                let dnc = part
                    .facet
                    .pin_attrs
                    .get(pin)
                    .is_some_and(|a| a.kind == "dnc");
                if !dnc
                    && !pins.is_placed(&name, pin)
                    && !covered(&name, pin, board, pins)
                    && let Failure::User(ds) = unconnected(pin, &name, "", &decl.name_at)
                {
                    found.extend(ds);
                }
            }
        }
    }
    if found.is_empty() {
        Ok(())
    } else {
        Err(Failure::User(found))
    }
}

/// Obligation 2: the required roles of the board ports.
fn check_ports(board: &mut Board, pins: &Pins) -> Result<(), Failure> {
    let mut unread = false;
    for p in &board.ports {
        let Some(roles) = required_roles(&p.proto) else {
            unread = true;
            continue;
        };
        for role in roles {
            if !pins.role_placed(&p.name, role) {
                let label = format!("{}.{role}", p.name);
                return Err(unconnected(&label, &p.name, "", &p.name_at));
            }
        }
    }
    if unread {
        board.skipped.push("unconnected_pin_roles".to_owned());
    }
    Ok(())
}

/// Obligation 3: the required roles of the ports of every module instance (decision N14-C82).
/// A port of a proto this table does not list has no roles read here (fail closed: a member of
/// one is `NotBuilt` in the netlist).
fn check_instances(board: &Board, pins: &Pins) -> Result<(), Failure> {
    for inst in &board.module_insts {
        for (port, roles) in pins.inst_ports(&inst.name) {
            for role in *roles {
                if !pins.is_placed(&inst.name, &format!("{port}.{role}")) {
                    let label = format!("{}.{port}.{role}", inst.name);
                    let owner = format!("{}.{port}", inst.name);
                    return Err(unconnected(&label, &owner, "", &inst.name_at));
                }
            }
        }
    }
    Ok(())
}

/// Obligation 4: the hand-written nets of one member with no testpoint on them.
fn check_single_pin_nets(
    board: &Board,
    hand_written: usize,
    open: &[String],
) -> Result<(), Failure> {
    let probed: BTreeSet<&str> = board
        .testpoint_nets
        .iter()
        .map(|(_, net)| net.as_str())
        .collect();
    for n in board.nets.iter().take(hand_written) {
        if let [only] = n.members.as_slice()
            && !probed.contains(n.name.as_str())
            && !open.contains(&n.name)
        {
            return Err(unconnected(&only.pin, &only.part, &n.name, &n.name_at));
        }
    }
    Ok(())
}

/// E1 `C50101` over `board`, after its member lists are placed.
///
/// # Errors
/// `C50101` at the part (an unconnected pin), the port (a required role in no list) or the net
/// (one member, no testpoint).
pub(crate) fn check_unconnected(
    board: &mut Board,
    pins: &Pins,
    hand_written: usize,
    open: &[String],
) -> Result<(), Failure> {
    check_parts(board, pins)?;
    check_ports(board, pins)?;
    check_instances(board, pins)?;
    check_single_pin_nets(board, hand_written, open)
}
