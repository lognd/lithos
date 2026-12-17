//! E1 `C50103 internal_node_split` (cuprite 7.5 E1, decision N14-C175): the pins of one facet
//! `paths` `join` set are joined inside the package, so those that sit on a list sit on one.
//!
//! A pin is on a list when it is a member of a `net`, a `rail` (`from` entries included) or a
//! `ref`; a pin on none (`nc`, or unlisted) is skipped. The first pin of the set that is on a
//! list names the node; the first later pin on a different list is the witness.
//!
//! An `exposed_pad` row whose `joins` names a pin is read the same way (note `exposed_pad_net`,
//! decisions N14-C89, N14-C98): the pad is the later pin, refused at its member when it is on a
//! different list than the named pin. `joins: none` reads nothing; a row with no `joins` is not
//! read (the ground-pin default is `unproved`, not built).
//!
//! Not read: a pin held by a bus expansion or a series line.

use std::collections::BTreeMap;

use cuprite_front::{Board, Failure, Member, Pos};

use crate::netlist::Pins;

/// `(part, pin)` to the name of the list holding it and where it is written.
fn listed<'a>(board: &'a Board, pins: &Pins) -> BTreeMap<(String, String), (&'a str, &'a Pos)> {
    let nets = board
        .nets
        .iter()
        .map(|n| (n.name.as_str(), n.members.iter().collect::<Vec<_>>()));
    let rails = board
        .rails
        .iter()
        .map(|r| (r.name.as_str(), r.pins().collect::<Vec<_>>()));
    let refs = board
        .refs
        .iter()
        .map(|r| (r.name.as_str(), r.members.iter().collect::<Vec<_>>()));
    let mut out = BTreeMap::new();
    for (name, members) in nets.chain(rails).chain(refs) {
        for m in members {
            let key = |m: &Member| pins.physical(m).ok();
            if let Some(k) = key(m) {
                out.entry(k).or_insert((name, &m.at));
            }
        }
    }
    out
}

/// The first join set, in part then row order, whose pins sit on two lists.
///
/// # Errors
/// `C50103` at the later pin.
pub(crate) fn check_internal_nodes(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let held = listed(board, pins);
    for (part, resolved) in &pins.parts {
        for (pad, joins) in &resolved.facet.pad_joins {
            let is_pad = resolved
                .facet
                .pin_attrs
                .get(pad)
                .is_some_and(|a| a.kind == "exposed_pad");
            if !is_pad || joins.is_empty() || joins == "none" {
                continue;
            }
            let at_pad = held.get(&(part.clone(), pad.clone()));
            let at_pin = held.get(&(part.clone(), joins.clone()));
            if let (Some((n1, at)), Some((n2, _))) = (at_pad, at_pin)
                && n1 != n2
            {
                let args = [
                    ("a", pad.as_str()),
                    ("b", joins.as_str()),
                    ("part", part.as_str()),
                    ("n1", *n1),
                    ("n2", *n2),
                ];
                return Err(Failure::user("C50103", at, &args));
            }
        }
        for row in resolved.facet.paths.iter().filter(|r| !r.join.is_empty()) {
            let mut on = row.join.iter().filter_map(|p| {
                held.get(&(part.clone(), p.clone()))
                    .map(|(list, at)| (p.as_str(), *list, *at))
            });
            let Some((a, first, _)) = on.next() else {
                continue;
            };
            if let Some((b, other, at)) = on.find(|(_, list, _)| *list != first) {
                let args = [
                    ("a", a),
                    ("b", b),
                    ("part", part.as_str()),
                    ("n1", first),
                    ("n2", other),
                ];
                return Err(Failure::user("C50103", at, &args));
            }
        }
    }
    Ok(())
}
