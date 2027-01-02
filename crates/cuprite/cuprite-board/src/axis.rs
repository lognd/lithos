//! `axis` lines (cuprite 7.4 State axes, decision N14-C108): the gang entries are read against
//! the facets' `states` and the board's nets.

use std::collections::BTreeMap;

use cuprite_front::{Axis, Board, Failure, Gang};

use crate::netlist::Pins;

/// The values a gang entry may take, or `None` when the entry is no state: `<part>.<state>`
/// reads the part's facet `states`, `<net>.level` is `low` or `high`.
fn values_of(gang: &Gang, board: &Board, pins: &Pins) -> Option<Vec<String>> {
    let (owner, state) = gang.entry.rsplit_once('.')?;
    if state == "level" && board.nets.iter().any(|n| n.name == owner) {
        return Some(vec!["low".to_owned(), "high".to_owned()]);
    }
    pins.parts.get(owner)?.facet.states.get(state).cloned()
}

fn malformed(axis: &Axis, what: &str, at: &cuprite_front::Pos) -> Failure {
    Failure::user(
        "C53118",
        at,
        &[("axis", axis.name.as_str()), ("what", what)],
    )
}

/// One gang entry: a state of its part, in one axis only, one value per point, each a value of
/// the state.
fn check_gang(
    axis: &Axis,
    gang: &Gang,
    board: &Board,
    pins: &Pins,
    seen: &mut BTreeMap<String, String>,
) -> Result<(), Failure> {
    let at = &gang.at;
    let entry = gang.entry.as_str();
    let Some(allowed) = values_of(gang, board, pins) else {
        return Err(malformed(axis, &format!("not_a_state {entry}"), at));
    };
    if let Some(other) = seen.insert(gang.entry.clone(), axis.name.clone()) {
        return Err(malformed(
            axis,
            &format!("ganged_twice {entry}: also in `axis {other}`"),
            at,
        ));
    }
    let (n, m) = (gang.values.len(), axis.points.len());
    if n != m {
        let what = format!("gang_length {entry}: {n} values for {m} points");
        return Err(malformed(axis, &what, at));
    }
    match gang.values.iter().find(|v| !allowed.contains(v)) {
        Some(v) => {
            let what = format!("value_unknown {entry}.{v}: no such value of the facet state");
            Err(malformed(axis, &what, at))
        }
        None => Ok(()),
    }
}

/// The `on` of an axis, when it has one, names a part of the board.
fn check_on(axis: &Axis, pins: &Pins) -> Result<(), Failure> {
    if let Some(on) = &axis.on {
        pins.facet(on, &axis.at)?;
    }
    Ok(())
}

/// `C53118 axis_malformed` over every `axis` line, in source order.
pub(crate) fn check_axes(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let mut seen = BTreeMap::new();
    for axis in &board.axes {
        check_on(axis, pins)?;
        for gang in &axis.gangs {
            check_gang(axis, gang, board, pins, &mut seen)?;
        }
    }
    Ok(())
}
