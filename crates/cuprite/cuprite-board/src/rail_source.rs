//! E4 on a rail (cuprite 7.5, decision N14-C166): `C50401 rail_source` for a source that
//! `from` does not name, and the `from [..]` list form.
//!
//! Counted here, the two sources 7.5 E4 states without a facet row: the source role of a port
//! (the `vin` of a `Power.dc.in`, the `vbus` of a `Usb.device` or `Usb.C.sink`) and a
//! `power_out` pin (the `power_out` pins of one part count once). A member of the rail that is
//! one of these and is not one of its `from` entries is an unnamed source. Not read, so named in
//! `skipped` as `rail_source`: a `from` entry of another kind (a diode cathode, a `paths` row),
//! the members through which another rail feeds this one, and whether the entries of a list are
//! exclusive (7.3 Conduction paths, rule 5).

use std::collections::BTreeSet;

use cuprite_front::{Board, Failure, Member, Rail};

use crate::netlist::Pins;

/// The `(proto, role)` pairs that are sources of a rail at board scope (7.5 E4).
const SOURCE_ROLES: [(&str, &str); 3] = [
    ("Power.dc.in", "vin"),
    ("Usb.device", "vbus"),
    ("Usb.C.sink", "vbus"),
];

/// The source `m` is, when it is one of the two kinds counted here: the port role itself, or the
/// part that holds a `power_out` pin.
fn source_of(m: &Member, board: &Board, pins: &Pins) -> Option<String> {
    if let Some(port) = board.ports.iter().find(|p| p.name == m.part) {
        let is_source = SOURCE_ROLES.contains(&(port.proto.as_str(), m.pin.as_str()));
        return is_source.then(|| format!("{}.{}", m.part, m.pin));
    }
    let (part, name) = pins.physical(m).ok()?;
    let attr = pins.parts.get(&part)?.facet.pin_attrs.get(&name)?;
    (attr.kind == "power_out").then_some(part)
}

/// `<part>.<pin>` as written.
fn label(m: &Member) -> String {
    format!("{}.{}", m.part, m.pin)
}

/// The members of `r` that are counted sources `from` does not name.
fn unnamed<'a>(r: &'a Rail, board: &Board, pins: &Pins) -> Vec<&'a Member> {
    let mut seen: BTreeSet<String> = r
        .feeds()
        .filter_map(|m| source_of(m, board, pins))
        .collect();
    let mut out = Vec::new();
    for m in &r.members {
        if let Some(source) = source_of(m, board, pins)
            && seen.insert(source)
        {
            out.push(m);
        }
    }
    out
}

/// `C50401` for a rail fed by `extra` beyond its `from` entries; the span is the rail's name.
fn too_many(r: &Rail, extra: &[&Member]) -> Failure {
    let named = r.feeds().count();
    let all: Vec<String> = r.feeds().chain(extra.iter().copied()).map(label).collect();
    let (n, m) = ((named + extra.len()).to_string(), named.to_string());
    let pins = all.join(", ");
    refusal(
        r,
        &format!(
            "rail `{}` is fed by {n} sources ({pins}) and names {m} after `from`; a rail has exactly one source unless `from [..]` lists each feed",
            r.name
        ),
    )
}

/// `C50401` at the name of `r`, with `cause` as its message.
fn refusal(r: &Rail, cause: &str) -> Failure {
    Failure::user("C50401", &r.name_at, &[("cause", cause)])
}

/// Whether the source count of `r` rests on something not read: an entry that is not a counted
/// kind, or a list whose entries are not shown exclusive.
fn partly_read(r: &Rail, board: &Board, pins: &Pins) -> bool {
    !r.also.is_empty() || r.feeds().any(|m| source_of(m, board, pins).is_none())
}

/// The first entry of a `from [..]` list of more than one entry that is a pin of a part whose
/// facet class is not `diode` (7.3 Objects, 7.5 E4, note `or_entry_not_diode`). A list that
/// names an `arbitrated_by` party, an entry that is a port role and a part with no facet are not
/// read; a list whose entries are diodes is not read further (the cathode and the anode rail of
/// each stay unchecked).
fn entry_not_diode<'a>(r: &'a Rail, board: &Board, pins: &Pins) -> Option<&'a Member> {
    if r.arbitrated || r.also.is_empty() {
        return None;
    }
    r.feeds().find(|m| {
        let is_port = board.ports.iter().any(|p| p.name == m.part);
        let class = pins.parts.get(&m.part).map(|p| p.facet.class.as_str());
        !is_port && class.is_some_and(|c| c != "diode")
    })
}

/// `C50401` for a `from` list entry that is no diode cathode; the span is the rail's name.
fn not_a_diode(r: &Rail, m: &Member) -> Failure {
    let cause = format!(
        "rail `{}` `from [..]` entry `{}` is no diode cathode (note or_entry_not_diode); a list without `arbitrated_by` names only diode cathodes whose anodes are on rails",
        r.name,
        label(m)
    );
    refusal(r, &cause)
}

/// E4 over the rails of `board`; names what it did not read in `board.skipped`.
///
/// # Errors
/// `C50401 rail_source` for the first rail, in source order, with a counted source `from` does
/// not name.
pub(crate) fn check_rail_sources(board: &mut Board, pins: &Pins) -> Result<(), Failure> {
    let mut unread = false;
    for r in &board.rails {
        if let Some(m) = entry_not_diode(r, board, pins) {
            return Err(not_a_diode(r, m));
        }
        let extra = unnamed(r, board, pins);
        if !extra.is_empty() {
            return Err(too_many(r, &extra));
        }
        unread |= partly_read(r, board, pins);
    }
    if unread {
        board.skipped.push("rail_source".to_owned());
    }
    Ok(())
}
