//! `cuprite-interchange` (layer L6): KiCad export and compare, manufacturing hand-off, views.
//!
//! Specified by lithos 14.1 (tasks T20, T45); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Built so far: the layout comparison of a `.kicad_pcb` file against a compiled board
//! (cuprite 7.20). Nothing else of the interchange is implemented yet.

mod kicad;
mod sexpr;
mod uuid;

pub use kicad::{Outcome, compare};
