//! The cap on the case points of one obligation over state axes (cuprite 7.4 State axes,
//! decision N14-C108): `C53119 case_space_exceeds_cap`.
//!
//! A row is counted when it quantifies state axes itself, with `over <axis>`, `over
//! <part>.<state>` (an unganged state) or `over switch` (every unganged state of the parts of
//! class `switch`). The axes a checker reads for a row with no `over` are not derived here.

use std::collections::BTreeSet;

use cuprite_front::{Board, Failure};

use crate::netlist::Pins;

/// `cases.max` when no `policy` states it (7.4, provisional).
const DEFAULT_CAP: u64 = 1024;

/// One factor of the product: an axis or an unganged part state, and its number of points.
type Factor = (String, u64);

/// The states no `axis` gangs, as `<part>.<state>` with their value counts, `switch` parts only
/// when `only_switch`.
fn unganged(board: &Board, pins: &Pins, only_switch: bool) -> Vec<Factor> {
    let ganged: BTreeSet<&str> = board
        .axes
        .iter()
        .flat_map(|a| a.gangs.iter().map(|g| g.entry.as_str()))
        .collect();
    let mut out = Vec::new();
    for (name, part) in &pins.parts {
        if only_switch && part.facet.class != "switch" {
            continue;
        }
        for (state, values) in &part.facet.states {
            let entry = format!("{name}.{state}");
            if !ganged.contains(entry.as_str()) {
                out.push((entry, values.len() as u64));
            }
        }
    }
    out
}

/// The factors one `over <path>` adds; an axis that is not a state axis (`power_mode`,
/// `mating`, `silicon_rev`, `supply_event`) adds none.
fn factors(path: &str, board: &Board, pins: &Pins) -> Vec<Factor> {
    if path == "switch" {
        return unganged(board, pins, true);
    }
    if let Some(a) = board.axes.iter().find(|a| a.name == path) {
        return vec![(a.name.clone(), a.points.len() as u64)];
    }
    unganged(board, pins, false)
        .into_iter()
        .filter(|(entry, _)| entry == path)
        .collect()
}

/// `C53119` for the first row, in source order, whose state-axis product exceeds `cases.max`.
pub(crate) fn check_case_space(board: &Board, pins: &Pins) -> Result<(), Failure> {
    let cap = board.cases_max.unwrap_or(DEFAULT_CAP);
    for row in &board.rows {
        let mut all: Vec<Factor> = row
            .over
            .iter()
            .flat_map(|p| factors(p, board, pins))
            .collect();
        let points = all.iter().fold(1_u64, |n, (_, k)| n.saturating_mul(*k));
        if points <= cap {
            continue;
        }
        all.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let third = |i: usize| all.get(i).cloned().unwrap_or_else(|| ("-".to_owned(), 1));
        let [(a, na), (b, nb), (c, nc)] = [third(0), third(1), third(2)];
        let (n, cap, na, nb, nc) = (
            points.to_string(),
            cap.to_string(),
            na.to_string(),
            nb.to_string(),
            nc.to_string(),
        );
        let args = [
            ("row", row.name.as_str()),
            ("n", n.as_str()),
            ("cap", cap.as_str()),
            ("a", a.as_str()),
            ("na", na.as_str()),
            ("b", b.as_str()),
            ("nb", nb.as_str()),
            ("c", c.as_str()),
            ("nc", nc.as_str()),
        ];
        return Err(Failure::user("C53119", &row.at, &args));
    }
    Ok(())
}
