//! The names a `require` row reads (cuprite 7.3a Obligation rows): the subject of a row kind and
//! the bare words of its claim must be declared on the board, else `R20201 name_unresolved`
//! at the name. Words after a `.`, calls, named arguments and the connectives of the claim
//! forms are no names; `proved_by` ids and sense-chain stage kinds are not read here.

use std::collections::BTreeSet;

use cuprite_front::{Board, Failure};

use crate::netlist::unresolved;

/// Words every board has: the scopes a claim may read without a declaration.
const BUILTIN: [&str; 8] = [
    "board",
    "pcb",
    "power_mode",
    "mating",
    "silicon_rev",
    "supply_event",
    "switch",
    "env",
];

/// Everything a claim may name at its root.
fn declared(board: &Board) -> BTreeSet<&str> {
    let mut out: BTreeSet<&str> = BUILTIN.into_iter().collect();
    out.extend(board.parts.iter().map(|p| p.name.as_str()));
    out.extend(board.ports.iter().map(|p| p.name.as_str()));
    out.extend(board.insts.iter().map(|i| i.name.as_str()));
    out.extend(board.module_insts.iter().map(|i| i.name.as_str()));
    out.extend(board.nets.iter().map(|n| n.name.as_str()));
    out.extend(board.rails.iter().map(|r| r.name.as_str()));
    out.extend(board.refs.iter().map(|r| r.name.as_str()));
    out.extend(board.modes.iter().map(|m| m.name.as_str()));
    out.extend(board.axes.iter().map(|a| a.name.as_str()));
    out.extend(board.buses.iter().map(|b| b.name.as_str()));
    out.extend(board.testpoints.iter().map(String::as_str));
    for c in &board.chains {
        out.insert(c.name.as_str());
        out.extend(c.stages.iter().map(|s| s.name.as_str()));
    }
    out
}

/// `R20201 name_unresolved` at the first name of a `require` row that the board does not declare.
pub(crate) fn check_rows(board: &Board) -> Result<(), Failure> {
    let known = declared(board);
    for row in &board.rows {
        let named = row.subject.iter().chain(row.names.iter());
        for (name, at) in named {
            if !known.contains(name.as_str()) {
                return Err(unresolved(name, at));
            }
        }
    }
    Ok(())
}
