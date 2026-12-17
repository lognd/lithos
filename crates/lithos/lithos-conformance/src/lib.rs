//! `lithos-conformance` (layer L7): the case runner of lithos 11.11.
//!
//! Specified by lithos 14.1.3 (task T30): it executes `lithos <verb> --format json` in each case
//! workspace and compares the record stream against `expect.toml`. It depends on
//! `lithos-protocol` and `regolith-diag` only and runs `lithos` as a process (lithos 14.2.2). It
//! is not installed with the toolchain.

pub mod differential;
pub mod exit;
pub mod image;
pub mod judge;
pub mod runner;
pub mod stanza;
pub mod stream;
