//! `cuprite-front` (layer L6): the reader of `.cup` boards and `.cupp` facets.
//!
//! Specified by lithos 14.1, tasks T20 and T45; the grammar is cuprite 7.3a and 7.3b.
//! Only the constructs `board_netlist` is built from today are read (facet parts, generic
//! parts, connectors, ports, `std.chopper` and `std.half_bridges` instances, nets, rails,
//! references and bonds, `unused`, `boot`, `identity` none or strap, power modes); any other
//! construct is [`Failure::NotBuilt`], naming it and its place, never a silent accept.
//! This crate opens no file.

mod board;
mod cursor;
mod facet;
mod waiver;

pub use board::{
    Axis, Board, Bond, Boot, Bus, BusMember, Chain, Clauses, Gang, GenericField, Inst, Member,
    Mode, ModeEntry, Module, ModuleInst, Net, Parasitic, Part, Port, PortField, ProtoDecl,
    ProtoRole, Rail, Refdes, Reference, Stage, Strap, Testpoint, Unused, Waiver, read_board,
};
pub use cursor::{Failure, Pos, Source};
pub use facet::{
    DRIVE_WORDS, Facet, I2cBus, I2cTarget, Interface, LogicRow, OPEN_SOURCE, PathRow, PinAttr,
    SpiFacet, read_facets,
};
