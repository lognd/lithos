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

/// Insert the `name` of every item of each listed field of the board.
macro_rules! insert_names {
    ($out:ident, $board:ident; $($field:ident),*) => {
        $(for item in &$board.$field {
            $out.insert(item.name.as_str());
        })*
    };
}

/// Everything a claim may name at its root.
pub(crate) fn declared(board: &Board) -> BTreeSet<&str> {
    let mut out: BTreeSet<&str> = BUILTIN.into_iter().collect();
    insert_names!(out, board; parts, ports, insts, module_insts, nets, rails, refs, modes, axes, buses, chains);
    out.extend(board.testpoints.iter().map(String::as_str));
    for chain in &board.chains {
        insert_names!(out, chain; stages);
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
