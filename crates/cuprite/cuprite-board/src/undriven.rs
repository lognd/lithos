//! E2 `C50201 undriven_input` on a signal net (cuprite 7.5 E2, decisions N14-L593, N14-L597): a
//! net with an input member has a driver in every case.
//!
//! A member is read as one of: an input (`gpio.in`, `gpio.in_pu`, `gpio.in_pd`, or a pin whose
//! facet row states `input: true` with no function), a driver (`gpio.out`, `gpio.od`, or a pin
//! whose facet `drive` is `push_pull`, `open_drain` or `open_source`), a pull (a resistor whose
//! far pin is on a rail or a ground, an internal pull by `gpio.in_pu`, `gpio.in_pd`, `pull(..)`
//! or the `reset` state of a pin that states no function), a contact of a `switch`, or an
//! external party (a port role, a position of a `connector` or `cable`: the mated side drives).
//!
//! A pin is a driver of its net only through a member of its own: an input pin that is also the
//! one driver does not drive itself, so a sole bidirectional pin leaves its net undriven. A
//! `tri_state` pin drives only when the board binds it `as gpio.out`.
//!
//! The worst case of a switch is open, a closed contact only adds a driver, so the net is read
//! once with every contact open. Not read: the net of a `safe` clause (its off level is a
//! `firmware_absent` fact), an `analog` net, a net with a member that is none of the above (a
//! part not read, a function of another kind): such a net is `unproved` for E2, never refused.

use cuprite_front::{Board, Failure, Member, Net};

use crate::netlist::{Pins, Resolved};

/// What one member is to the driver count of its net.
#[derive(PartialEq, Eq, Clone, Copy)]
enum MemberRead {
    /// Reads the net.
    Input,
    /// Drives the net.
    Driver,
    /// Reads the net and can drive it (a push-pull or open-drain pin with no function stated).
    Both,
    /// A pull to a reference.
    Pull,
    /// A contact of a switch: open in the worst case.
    Contact,
    /// Another board's, or a party that drives the net outside this netlist.
    External,
    /// Adds nothing to the net (a capacitor, a pin that states neither `input` nor `drive`).
    Inert,
    /// Not read: the net cannot be refused on what it holds.
    Unread,
}

/// The reference a pull ends on: its far pin is on a rail or a ground of the board.
fn far_on_reference(m: &Member, board: &Board) -> bool {
    let far = if m.pin == "p1" { "p2" } else { "p1" };
    let there = |p: &Member| p.part == m.part && p.pin == far;
    board.rails.iter().any(|r| r.pins().any(there))
        || board
            .refs
            .iter()
            .any(|g| g.kind == "ground" && g.members.iter().any(there))
}

/// An internal pull of `m` by its function, its `pull(..)` suffix, or (no function) its reset.
fn internal_pull(m: &Member, reset: &str) -> bool {
    match (m.pull.as_deref(), m.function.as_deref()) {
        (Some(_), _) => true,
        (None, Some(f)) => matches!(f, "gpio.in_pu" | "gpio.in_pd"),
        (None, None) => matches!(reset, "pull_up" | "pull_down"),
    }
}

/// A signal pin of a chip read through its facet row. Other classes (a `fet` gate, a `regulator`
/// enable, a `fpga` ball whose direction is the interface's) are not read for E2.
fn chip_pin(m: &Member, r: &Resolved, pin: &str) -> MemberRead {
    let Some(a) = r.facet.pin_attrs.get(pin) else {
        return MemberRead::Unread;
    };
    let drives = matches!(a.drive.as_str(), "push_pull" | "open_drain" | "open_source");
    let stated = m.function.as_deref();
    if matches!(stated, Some("gpio.out" | "gpio.od")) {
        return MemberRead::Driver;
    }
    if stated.is_some_and(|f| !f.starts_with("gpio.in")) {
        return MemberRead::Unread;
    }
    if stated.is_none() && !(drives || a.input) {
        return MemberRead::Unread;
    }
    match (
        internal_pull(m, &a.reset),
        drives,
        stated.is_some() || a.input,
    ) {
        (true, _, _) => MemberRead::Pull,
        (false, true, true) if stated.is_none() => MemberRead::Both,
        (false, true, _) if stated.is_none() => MemberRead::Driver,
        _ => MemberRead::Input,
    }
}

/// What `m` is to its net.
fn part_of(m: &Member, board: &Board, pins: &Pins) -> MemberRead {
    if board.ports.iter().any(|p| p.name == m.part) {
        return MemberRead::External;
    }
    let Ok((part, pin)) = pins.physical(m) else {
        return MemberRead::Unread;
    };
    let Some(r) = pins.parts.get(&part) else {
        return MemberRead::Unread;
    };
    match r.facet.class.as_str() {
        "connector" | "cable" => MemberRead::External,
        "switch" => MemberRead::Contact,
        "capacitor" => MemberRead::Inert,
        "ic" | "mcu" | "adc" | "sensor" | "gate_driver" | "logic" => chip_pin(m, r, &pin),
        "resistor" if far_on_reference(m, board) => MemberRead::Pull,
        _ => MemberRead::Unread,
    }
}

/// The first mode of the board, else `run`.
fn mode_of(board: &Board) -> String {
    board
        .modes
        .first()
        .map_or_else(|| "run".to_owned(), |m| m.name.clone())
}

/// The case of the refusal: the mode, with the first open contact when the net holds one.
fn case_of(net: &Net, members: &[MemberRead], board: &Board) -> String {
    let mode = mode_of(board);
    let contact = net
        .members
        .iter()
        .zip(members)
        .find(|(_, p)| **p == MemberRead::Contact)
        .map(|(m, _)| m);
    contact.map_or(mode.clone(), |m| format!("{mode}, switch.{}.open", m.part))
}

/// Whether every input of the net has a driver other than itself.
fn driven(members: &[MemberRead]) -> bool {
    let has = |want: MemberRead| members.iter().filter(|p| **p == want).count();
    let (pulls, external) = (has(MemberRead::Pull), has(MemberRead::External));
    let (drivers, both) = (has(MemberRead::Driver), has(MemberRead::Both));
    if pulls + external > 0 || drivers > 0 {
        return true;
    }
    both > 1
}

/// Whether the net has an input member.
fn reads(members: &[MemberRead]) -> bool {
    members
        .iter()
        .any(|p| matches!(p, MemberRead::Input | MemberRead::Both))
}

/// A `floating_ok` waiver of `net`.
fn waived(net: &Net, board: &Board) -> bool {
    board
        .waivers
        .iter()
        .any(|w| w.slug == "floating_ok" && w.owner == net.name)
}

/// `C50201` at the name of `net`, for the input `pin`.
fn refusal(net: &Net, pin: &Member, case: &str) -> Failure {
    let pin = format!("{}.{}", pin.part, pin.pin);
    let args = [
        ("net", net.name.as_str()),
        ("mode", case),
        ("pin", pin.as_str()),
        ("connector", ""),
    ];
    Failure::user("C50201", &net.name_at, &args)
}

/// E2 over the first `count` nets of `board`, the hand-written ones. Returns the facts it could
/// not read, one per net (`unproved: <net>.member`).
///
/// # Errors
/// `C50201 undriven_input` for the first net, in source order, that has an input member and no
/// driver in the worst case, and no `floating_ok` waiver. A net of `open` (the flat board's nets
/// that hold a shut side of an instance) is read as not read.
pub(crate) fn check_undriven(
    board: &Board,
    pins: &Pins,
    count: usize,
    open: &[String],
) -> Result<Vec<String>, Failure> {
    let mut unread = Vec::new();
    for net in board.nets.iter().take(count) {
        if net.ty == "analog" || net.safe.is_some() || waived(net, board) {
            continue;
        }
        let parts: Vec<MemberRead> = net
            .members
            .iter()
            .map(|m| part_of(m, board, pins))
            .collect();
        if !reads(&parts) || driven(&parts) {
            continue;
        }
        // a net that holds a shut port of an instance has lost a member in the flat step: what
        // drove it is not read, so it is `unproved`, not refused
        if parts.contains(&MemberRead::Unread) || open.contains(&net.name) {
            unread.push(format!("{}.member_unread", net.name));
            continue;
        }
        let input = net
            .members
            .iter()
            .zip(&parts)
            .find(|(_, p)| matches!(p, MemberRead::Input | MemberRead::Both))
            .map(|(m, _)| m);
        if let Some(input) = input {
            return Err(refusal(net, input, &case_of(net, &parts, board)));
        }
    }
    Ok(unread)
}
