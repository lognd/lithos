//! E15 probes, the part that reads a testpoint that states too little (cuprite 7.5, decision
//! N14-L906).
//!
//! A testpoint with no `side` or no `class` is counted by no row. A rail or a `ref .. : ground`
//! whose only probes lack one is `unproved: missing_fact <testpoint>.side` (or `.class`) for the
//! first such testpoint in name order, and one complete probe on the same net proves it. A rail
//! or ground with no probe at all is `C51501 rail_unprobed`, which no code here raises yet: E15
//! stays on the not-run list, so the row is unchecked either way (fail closed).

use cuprite_front::{Board, Testpoint};

/// The facts E15 lacks, one `unproved: missing_fact ..` string each, in net order.
pub(crate) fn check_probe_facts(board: &Board) -> Vec<String> {
    let nets = board.rails.iter().map(|r| r.name.as_str()).chain(
        board
            .refs
            .iter()
            .filter(|r| r.kind == "ground")
            .map(|r| r.name.as_str()),
    );
    let mut out = Vec::new();
    for net in nets {
        let mut probes: Vec<&Testpoint> = board
            .testpoint_rows
            .iter()
            .filter(|t| t.net.as_deref() == Some(net))
            .collect();
        if probes.is_empty() || probes.iter().any(|t| complete(t)) {
            continue;
        }
        probes.sort_by(|a, b| a.name.cmp(&b.name));
        let first = probes[0];
        for (key, value) in [("side", &first.side), ("class", &first.class)] {
            if value.is_none() {
                out.push(format!("unproved: missing_fact {}.{key}", first.name));
            }
        }
    }
    out
}

/// A probe that states both its side and its class.
fn complete(t: &Testpoint) -> bool {
    t.side.is_some() && t.class.is_some()
}
