//! `cuprite-board` (layer L6): the board model and its netlist.
//!
//! Specified by lithos 14.1, tasks T20 and T45; the carry is cuprite 7.12. [`compile_board`]
//! resolves the parts of one board against the facets of its packages and builds
//! `BoardNetlist@1`. The electrical rules (ERC) are not run here. This crate opens no file.

mod chain;
mod generic;
mod netlist;
mod transfer;

pub use netlist::{Compiled, compile_board};
