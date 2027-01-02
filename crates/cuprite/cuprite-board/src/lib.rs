//! `cuprite-board` (layer L6): the board model and its netlist.
//!
//! Specified by lithos 14.1, tasks T20 and T45; the carry is cuprite 7.12. [`compile_board`]
//! resolves the parts of one board against the facets of its packages and builds
//! `BoardNetlist@1`. The electrical rules (ERC) are not run here. This crate opens no file.

mod af_conflict;
mod axis;
mod bridge_netlist;
mod bus;
mod case_space;
mod chain;
mod conduct;
mod contention;
mod e15;
mod e16;
mod enable;
mod erc;
mod facet_consistency;
mod flat;
mod flat_entry;
mod flat_read;
mod fpga_if;
mod generic;
mod ground_reference;
mod i2c_addr;
mod internal_node;
mod layout;
mod module_says;
mod module_scope;
mod module_wire;
mod names;
mod net_type;
mod netlist;
mod one_shot;
mod one_shot_solve;
mod pull_budget;
mod pull_limits;
mod pull_path;
mod pull_rise;
mod rail_source;
mod rows;
mod spi_mode;
mod transfer;
mod unconnected;
mod undriven;
mod untyped_value;

pub use erc::Erc;
pub use layout::{Component, Hole, Layout, NetPads, Outline, ThermalPad};
pub use netlist::{Compiled, compile_board};
