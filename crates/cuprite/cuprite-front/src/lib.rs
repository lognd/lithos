//! `cuprite-front` (layer L6): the reader of `.cup` boards and `.cupp` facets.
//!
//! Specified by lithos 14.1, tasks T20 and T45; the grammar is cuprite 7.3a and 7.3b.
//! Only the constructs `board_netlist` is built from today are read (facet parts, nets,
//! rails, a ground reference, `unused`, `boot`, `identity: none`, power modes); any other
//! construct is [`Failure::NotBuilt`], naming it and its place, never a silent accept.
//! This crate opens no file.

mod board;
mod cursor;
mod facet;

pub use board::{
    Board, Boot, Member, Mode, ModeEntry, Net, Part, Rail, Reference, Unused, read_board,
};
pub use cursor::{Failure, Pos, Source};
pub use facet::{Facet, read_facets};
