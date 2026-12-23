//! E3 on a net (cuprite 7.5, decisions N14-C92 and N14-C165): `C50301 driver_contention`, and
//! the `arbitrated_by <party>` clause of a net that lifts it. A member of a rail or of a ground
//! reference placed `as gpio.out` is an enabled output on a supply: the same refusal (N14-C62,
//! N14-C167).
//!
//! Read: the nets of type `push_pull` (a driver is a member that enables a push-pull output)
//! and `analog` (a driver is a member whose facet pin states a `drive` model). A net that
//! states `arbitrated_by` is not refused; the party owes the proof, so the row is `unproved`
//! (7.11) and is named in the notes. Not read: the enable of a driver (a `when`, a state, a
//! program-driven level), open-drain nets (`C50302`), nets a `bus` derives, a rail or ground
//! member whose output is a facet `drive` model rather than a stated `gpio.out` row. A net with a member whose direction is not read is named, never refused.

use cuprite_front::{Board, Failure, Member, Net};

use crate::netlist::Pins;

/// What one member of a net does to it.
#[derive(PartialEq, Eq)]
pub(crate) enum Role {
    /// Enables an output on the net.
    Driver,
    /// Reads the net or states no output.
    Passive,
    /// A peripheral function of a pin whose facet row states no output.
    Unread,
    /// Drives while the pins its facet `logic` row names in `when` hold their levels (E3).
    Gated,
}

/// The function names that make a pin an input (cuprite 7.3 `af`, built-in rows).
pub(crate) const INPUT_ROWS: [&str; 4] = ["gpio.in", "gpio.in_pu", "gpio.in_pd", "analog"];

/// The `drive` model and the reset state of the pin `m` places, empty when it states none.
pub(crate) fn attrs<'a>(m: &Member, pins: &'a Pins) -> (&'a str, &'a str) {
    let Ok((part, name)) = pins.physical(m) else {
        return ("", "");
    };
    pins.parts
        .get(&part)
        .and_then(|p| p.facet.pin_attrs.get(&name))
        .map_or(("", ""), |a| (a.drive.as_str(), a.reset.as_str()))
}

/// The role of `m` on a net of type `ty`.
pub(crate) fn role(ty: &str, m: &Member, pins: &Pins) -> Role {
    let (drive, reset) = attrs(m, pins);
    if ty == "analog" {
        return if drive.is_empty() {
            Role::Passive
        } else {
            Role::Driver
        };
    }
    match m.function.as_deref() {
        Some("gpio.out") => Role::Driver,
        Some(f) if INPUT_ROWS.contains(&f) => Role::Passive,
        Some(_) if drive != "push_pull" => Role::Unread,
        // A push-pull pin that rests high-Z is gated by an enable (a chip select, 7.3 `reset`).
        _ if drive == "push_pull" && crate::enable::is_gated(m, pins) => Role::Gated,
        _ if drive == "push_pull" && reset == "high_z" => Role::Unread,
        _ if drive == "push_pull" => Role::Driver,
        _ => Role::Passive,
    }
}

/// `<part>.<pin>` as written.
fn label(m: &Member) -> String {
    format!("{}.{}", m.part, m.pin)
}

/// The first two drivers of `net`, in source order, and the members whose output is not read.
fn survey<'a>(net: &'a Net, pins: &Pins) -> (Vec<&'a Member>, Vec<&'a Member>) {
    let (mut drivers, mut unread) = (Vec::new(), Vec::new());
    for m in &net.members {
        match role(&net.ty, m, pins) {
            Role::Driver => drivers.push(m),
            Role::Unread => unread.push(m),
            Role::Passive | Role::Gated => {}
        }
    }
    (drivers, unread)
}

/// The cause of a contention on `net`: what the two drivers are and why the net is refused.
fn cause(net: &Net, a: &Member, b: &Member) -> String {
    let (a, b, n) = (label(a), label(b), &net.name);
    if net.ty == "analog" {
        format!(
            "members `{a}` and `{b}` of analog net `{n}` state a `drive` model and the net states no `arbitrated_by`"
        )
    } else {
        format!(
            "drivers `{a}` and `{b}` on net `{n}` can be enabled together at differing levels and the net states no `arbitrated_by`"
        )
    }
}

/// `C50301` for the second driver of `net`; the span is that member.
fn contention(net: &Net, a: &Member, b: &Member) -> Failure {
    let why = cause(net, a, b);
    Failure::user("C50301", &b.at, &[("cause", why.as_str())])
}

/// The note of a net that states `arbitrated_by`: the party owes the proof (7.11, N14-C46).
fn unproved(net: &Net, party: &str) -> String {
    format!(
        "arbitrated_by {party} on net {}: unproved, no proof carry; a release refuses it as R26301 export_unproved",
        net.name
    )
}

/// The note of a net with members whose output is not read.
fn unread_note(net: &Net, unread: &[&Member]) -> String {
    let pins: Vec<String> = unread.iter().map(|m| label(m)).collect();
    format!(
        "driver_contention: net {}: output of {} not read",
        net.name,
        pins.join(", ")
    )
}

/// `C50301` for the first member of a rail or a ground placed `as gpio.out`: an enabled output
/// on a supply. `kind` is `rail` or `ground`.
fn supply_output(kind: &str, name: &str, members: &[Member]) -> Option<Failure> {
    let m = members
        .iter()
        .find(|m| m.function.as_deref() == Some("gpio.out"))?;
    let why = format!(
        "output `{}` is enabled on {kind} `{name}`, which is a supply and takes no driver",
        label(m)
    );
    Some(Failure::user("C50301", &m.at, &[("cause", why.as_str())]))
}

/// The first enabled output on a rail or a ground of `board`, rails first, in source order.
fn supply_contention(board: &Board) -> Option<Failure> {
    let rails = board
        .rails
        .iter()
        .filter_map(|r| supply_output("rail", &r.name, &r.members));
    let refs = board
        .refs
        .iter()
        .filter(|r| r.kind == "ground")
        .filter_map(|r| supply_output("ground", &r.name, &r.members));
    rails.chain(refs).next()
}

/// E3 over the hand-written nets of `board`. Names what it did not read in `board.skipped`
/// and returns the notes.
///
/// # Errors
/// `C50301 driver_contention` for the first net, in source order, with two drivers and no
/// `arbitrated_by`.
pub(crate) fn check_contention(board: &mut Board, pins: &Pins) -> Result<Vec<String>, Failure> {
    if let Some(refusal) = supply_contention(board) {
        return Err(refusal);
    }
    let mut notes = Vec::new();
    let mut unread_seen = false;
    for net in &board.nets {
        if !matches!(net.ty.as_str(), "push_pull" | "analog") {
            continue;
        }
        let (drivers, unread) = survey(net, pins);
        if let Some(party) = &net.arbitrated_by {
            notes.push(unproved(net, party));
        } else if let [a, b, ..] = drivers.as_slice() {
            return Err(contention(net, a, b));
        }
        if !unread.is_empty() && drivers.len() + unread.len() >= 2 {
            unread_seen = true;
            notes.push(unread_note(net, &unread));
        }
    }
    if unread_seen {
        board.skipped.push("driver_contention".to_owned());
    }
    Ok(notes)
}
