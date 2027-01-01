//! What a module says and v0 does not check (cuprite 7.3, decision N14-M257): the fields of a
//! port of a module and its `proves` clause are read and compared with nothing. Each is named
//! once per placed module, `port_bands:<module>` and `proves:<module>`; a module that no board
//! of the file places is listed for `cup check` to say so.

use std::collections::BTreeSet;

use cuprite_front::{Board, Module};

/// What the modules of a file say, and which of them no board places.
#[derive(Debug, Default)]
pub(crate) struct Said {
    /// The `not checked` names, once for each placed module.
    pub named: Vec<String>,
    /// The modules that nothing places, in source order.
    pub unplaced: Vec<String>,
}

/// The names of the modules that an `inst` of the board, or of a module body, places.
fn placed(board: &Board) -> BTreeSet<&str> {
    let mut names: BTreeSet<&str> = board
        .module_insts
        .iter()
        .map(|i| i.module.as_str())
        .collect();
    let inner = board.modules.iter().filter_map(|m| m.body.as_ref());
    names.extend(inner.flat_map(|b| b.module_insts.iter().map(|i| i.module.as_str())));
    names
}

/// A port of the module states a field besides its transient record.
fn has_port_bands(module: &Module) -> bool {
    let ports = module.body.iter().flat_map(|b| &b.ports);
    ports.flat_map(|p| &p.fields).any(|f| f.key != "transient")
}

/// The names one placed module adds.
fn names_of(module: &Module) -> Vec<String> {
    let mut names = Vec::new();
    if has_port_bands(module) {
        names.push(format!("port_bands:{}", module.name));
    }
    if module.proves {
        names.push(format!("proves:{}", module.name));
    }
    names
}

/// What the modules of `board` say and where nothing places them.
pub(crate) fn said(board: &Board) -> Said {
    let placed = placed(board);
    let mut out = Said::default();
    for module in &board.modules {
        if placed.contains(module.name.as_str()) {
            out.named.extend(names_of(module));
        } else {
            out.unplaced.push(module.name.clone());
        }
    }
    out
}
