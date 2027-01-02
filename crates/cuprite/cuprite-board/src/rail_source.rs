//! E4 on a rail (cuprite 7.5, decision N14-C166): `C50401 supply_back_fed` for a source that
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

use cuprite_front::{Board, Failure, Member, Port, ProtoRole, Rail};

use crate::netlist::Pins;

/// The `(proto, role)` pairs that are sources of a rail at board scope (7.5 E4).
const SOURCE_ROLES: [(&str, &str); 3] = [
    ("Power.dc.in", "vin"),
    ("Usb.device", "vbus"),
    ("Usb.C.sink", "vbus"),
];

/// The roles of the project proto a port of `proto` (`Name` or `Name.face`) names, when the
/// board declares one.
pub(crate) fn project_roles<'a>(board: &'a Board, proto: &str) -> Option<Vec<&'a str>> {
    let (decl, _) = project_proto(board, proto)?;
    Some(decl.roles.iter().map(|r| r.name.as_str()).collect())
}

/// The declaration of the project proto `proto` (`Name` or `Name.face`) names and its face.
fn project_proto<'a>(
    board: &'a Board,
    proto: &str,
) -> Option<(&'a cuprite_front::ProtoDecl, &'a str)> {
    let (name, face) = proto.split_once('.').unwrap_or((proto, ""));
    let decl = board.protos.iter().find(|d| d.name == name)?;
    let face = decl
        .faces
        .iter()
        .find(|f| f.as_str() == face)
        .map_or("", String::as_str);
    Some((decl, face))
}

/// The `power` role `m` is on a port of a project proto, with the port.
fn project_power<'a>(m: &Member, board: &'a Board) -> Option<(&'a Port, &'a ProtoRole, &'a str)> {
    let port = board.ports.iter().find(|p| p.name == m.part)?;
    let (decl, face) = project_proto(board, &port.proto)?;
    let role = decl
        .roles
        .iter()
        .find(|r| r.name == m.pin && r.kind == "power")?;
    Some((port, role, face))
}

/// Whether the project proto `power` role `m` is a source of a rail (7.6, decision N14-L907):
/// `from: any`, or a `from` that names the other face; a role with no `from` is neither (it is
/// `unproved`, see [`missing_from`]).
fn project_source(m: &Member, board: &Board) -> Option<bool> {
    let (_, role, face) = project_power(m, board)?;
    Some(match role.from.as_deref() {
        None => false,
        Some("any") => true,
        Some(from) => from != face,
    })
}

/// The E4 facts of the project proto `power` roles with no `from` that a rail holds, once per
/// role in source order (7.5 E4, 7.6, decision N14-L907).
pub(crate) fn missing_from(board: &Board) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in board.rails.iter().flat_map(Rail::pins) {
        if let Some((_, role, _)) = project_power(m, board)
            && role.from.is_none()
        {
            let fact = format!("unproved: missing_fact {}.{}.from", m.part, m.pin);
            if !out.contains(&fact) {
                out.push(fact);
            }
        }
    }
    out
}

/// The source `m` is, when it is one of the two kinds counted here: the port role itself, or the
/// part that holds a `power_out` pin.
fn source_of(m: &Member, r: &Rail, board: &Board, pins: &Pins) -> Option<String> {
    if board.module_insts.iter().any(|i| i.name == m.part) {
        // what a placed module feeds is read by `module_wire`, behind its own rails
        return None;
    }
    if let Some(port) = board.ports.iter().find(|p| p.name == m.part) {
        if let Some(source) = project_source(m, board) {
            return source.then(|| label(m));
        }
        let is_source = SOURCE_ROLES.contains(&(port.proto.as_str(), m.pin.as_str()));
        return is_source.then(|| label(m));
    }
    let (part, name) = pins.physical(m).ok()?;
    let attr = pins.parts.get(&part)?.facet.pin_attrs.get(&name)?;
    if attr.kind == "power_out" {
        return Some(part);
    }
    (anodes_on_rails(m, r, board, pins) > 0).then(|| label(m))
}

/// How many elements of the diode cathode `m` have their anode on a rail other than `r`
/// (decision N14-C79: a common cathode feeds a rail once per such element); 0 for any pin that
/// is not a diode cathode.
fn anodes_on_rails(m: &Member, r: &Rail, board: &Board, pins: &Pins) -> usize {
    let Some(part) = pins.parts.get(&m.part) else {
        return 0;
    };
    let on_other = |anode: &&&str| {
        let there = |p: &Member| p.part == m.part && p.pin == **anode;
        board
            .rails
            .iter()
            .any(|o| o.name != r.name && o.pins().any(there))
    };
    part.facet.anodes_of(&m.pin).iter().filter(on_other).count()
}

/// `<part>.<pin>` as written.
fn label(m: &Member) -> String {
    format!("{}.{}", m.part, m.pin)
}

/// The members of `r` that are counted sources `from` does not name.
fn unnamed<'a>(r: &'a Rail, board: &Board, pins: &Pins) -> Vec<&'a Member> {
    let mut seen: BTreeSet<String> = r
        .feeds()
        .filter_map(|m| source_of(m, r, board, pins))
        .collect();
    let mut out = Vec::new();
    for m in &r.members {
        if let Some(source) = source_of(m, r, board, pins)
            && seen.insert(source)
        {
            out.push(m);
        }
    }
    out
}

/// The message of a rail fed by `extra` beyond its `from` entries.
fn count_cause(r: &Rail, extra: &[&Member]) -> String {
    let pins: Vec<String> = r.feeds().chain(extra.iter().copied()).map(label).collect();
    format!(
        "rail `{}` is fed by {} sources ({}) and names {} after `from`; a rail has exactly one source unless `from [..]` lists each feed",
        r.name,
        pins.len(),
        pins.join(", "),
        pins.len() - extra.len()
    )
}

/// `C50401` at the name of `r`, with `cause` as its message.
fn refusal(r: &Rail, cause: &str) -> Failure {
    Failure::user("C50401", &r.name_at, &[("cause", cause)])
}

/// Whether the source count of `r` rests on something not read: an entry that is not a counted
/// kind, or a list whose entries are not shown exclusive.
fn partly_read(r: &Rail, board: &Board, pins: &Pins) -> bool {
    !r.also.is_empty() || r.feeds().any(|m| source_of(m, r, board, pins).is_none())
}

/// The first entry of a `from [..]` list of more than one entry that is a pin of a part whose
/// facet class is not `diode`, or that is a port role (7.3 Objects, 7.5 E4, note
/// `or_entry_not_diode`, decision N14-C177: two supplies tied with no diode backfeed one
/// another). A list that names an `arbitrated_by` party and a part with no facet are not read; a
/// list whose entries are diodes is not read further (the cathode and the anode rail of each stay
/// unchecked).
fn entry_not_diode<'a>(r: &'a Rail, board: &Board, pins: &Pins) -> Option<&'a Member> {
    if r.arbitrated || r.also.is_empty() {
        return None;
    }
    r.feeds().find(|m| {
        let is_port = board.ports.iter().any(|p| p.name == m.part);
        let class = pins.parts.get(&m.part).map(|p| p.facet.class.as_str());
        is_port || class.is_some_and(|c| c != "diode")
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

/// `C50401` for a common cathode named without a list while several of its elements have their
/// anodes on rails (decision N14-C79); the span is the rail's name.
fn common_cathode_unlisted(r: &Rail, board: &Board, pins: &Pins) -> Option<Failure> {
    if r.listed || r.arbitrated {
        return None;
    }
    let n = anodes_on_rails(&r.from, r, board, pins);
    let from = label(&r.from);
    (n >= 2).then(|| {
        let cause = format!(
            "rail `{}` names one source `{from}` but it feeds the rail from {n} elements whose anodes are on rails; write `from [{from}]` for the diode-OR",
            r.name
        );
        refusal(r, &cause)
    })
}

/// The cathode of a diode, on the net behind the inductor that `r` names in `from`, whose anode
/// is on a rail: such a net is no switch node (decision N14-C77).
fn rail_anode_cathode<'a>(r: &Rail, board: &'a Board, pins: &Pins) -> Option<&'a Member> {
    let facet = &pins.parts.get(&r.from.part)?.facet;
    if facet.class != "inductor" {
        return None;
    }
    let far = facet.pins.iter().find(|p| **p != r.from.pin)?;
    let behind = |m: &Member| m.part == r.from.part && m.pin == *far;
    let net = board.nets.iter().find(|n| n.members.iter().any(behind))?;
    net.members
        .iter()
        .find(|m| anodes_on_rails(m, r, board, pins) > 0)
}

/// `C50401` note `from_not_source` for a single `from` that is an inductor pin behind a net that
/// holds a diode cathode whose anode is on a rail (7.3, decisions N14-C64, N14-C77); the span is
/// the rail's name.
fn inductor_from_not_source(r: &Rail, board: &Board, pins: &Pins) -> Option<Failure> {
    if r.listed || r.arbitrated {
        return None;
    }
    let d = rail_anode_cathode(r, board, pins)?;
    let cause = format!(
        "rail `{}` `from {}` names no source (note from_not_source): the net behind the inductor holds the cathode `{}` of a diode whose anode is on a rail, so it is no switch node",
        r.name,
        label(&r.from),
        label(d)
    );
    Some(refusal(r, &cause))
}

/// The `(part, pin)` of `m` when its facet pin is `power_in` and no rail holds it.
fn unrailed_power_in(m: &Member, board: &Board, pins: &Pins) -> Option<(String, String)> {
    let (part, name) = pins.physical(m).ok()?;
    let attr = pins.parts.get(&part)?.facet.pin_attrs.get(&name)?;
    let on_rail = board
        .rails
        .iter()
        .any(|r| r.pins().any(|p| p.part == m.part && p.pin == m.pin));
    (attr.kind == "power_in" && !on_rail).then_some((part, name))
}

/// E4 `C50402 supply_pin_unfed` for the first `power_in` pin, in source order, that a net holds
/// and no rail does (cuprite 7.5 E4). A pin on no member list is `C50101` (E1 refuses it before this runs),
/// and a pin written `nc` is on no net.
///
/// # Errors
/// `C50402` at the pin.
pub(crate) fn check_power_in_railed(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let members = board.nets.iter().flat_map(|n| &n.members);
    for m in members {
        if let Some((part, pin)) = unrailed_power_in(m, board, pins) {
            return Err(Failure::user(
                "C50402",
                &m.at,
                &[("pin", pin.as_str()), ("part", part.as_str())],
            ));
        }
    }
    Ok(())
}

/// E1 `C50102 dnc_connected` for the first `dnc` pin, in source order, that a net holds
/// (cuprite 7.5 E1, decision N14-C174). A `dnc` pin floats; a pin on no net is not read here.
///
/// # Errors
/// `C50102` at the pin.
pub(crate) fn check_dnc_floats(board: &Board, pins: &Pins) -> Result<(), Failure> {
    for n in &board.nets {
        for m in &n.members {
            let Ok((part, pin)) = pins.physical(m) else {
                continue;
            };
            let kind = pins
                .parts
                .get(&part)
                .and_then(|p| p.facet.pin_attrs.get(&pin));
            if kind.is_some_and(|a| a.kind == "dnc") {
                let args = [
                    ("pin", pin.as_str()),
                    ("part", part.as_str()),
                    ("net", n.name.as_str()),
                ];
                return Err(Failure::user("C50102", &m.at, &args));
            }
        }
    }
    Ok(())
}

/// E4 over the rails of `board`; names what it did not read in `board.skipped`.
///
/// # Errors
/// `C50401 supply_back_fed` for the first rail, in source order, with a counted source `from` does
/// not name.
pub(crate) fn check_rail_sources(board: &mut Board, pins: &Pins) -> Result<(), Failure> {
    let mut unread = false;
    for r in &board.rails {
        if let Some(m) = entry_not_diode(r, board, pins) {
            return Err(not_a_diode(r, m));
        }
        if let Some(f) = common_cathode_unlisted(r, board, pins) {
            return Err(f);
        }
        if let Some(f) = inductor_from_not_source(r, board, pins) {
            return Err(f);
        }
        let extra = unnamed(r, board, pins);
        if !extra.is_empty() {
            return Err(refusal(r, &count_cause(r, &extra)));
        }
        unread |= partly_read(r, board, pins);
    }
    if unread {
        board.skipped.push("rail_source".to_owned());
    }
    Ok(())
}
