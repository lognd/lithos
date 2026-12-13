//! `quartzite-rt`: startup and the vector table as one `LIR@1` unit, and from stage S3 the helpers
//! (lithos 14.4 IC-OBJ; quartzite 29.5.5; decision N14-Q231).
//!
//! STUB (ticket ~ST200V7): [`startup_unit`] is `todo!()`.
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_lir::{LirUnit, Symbol};

/// One `init:` step of the `runtime` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InitStep {
    /// `zero(.bss)` of a region.
    Zero {
        /// The region.
        region: Symbol,
    },
    /// `copy(.data, from: ..)` into a region.
    Copy {
        /// The region.
        region: Symbol,
    },
}

/// The idle choice of the entry's tail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idle {
    /// `wait` in the idle loop.
    Wait,
    /// A spin loop.
    Spin,
}

/// The input of the startup generator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartupSpec {
    /// Architecture profile id.
    pub arch: Symbol,
    /// The address space (`stack`).
    pub space: Symbol,
    /// The vector list after the stack pointer word; `None` is an unused slot.
    pub vectors: Vec<Option<Symbol>>,
    /// The init steps, by region.
    pub init: Vec<InitStep>,
    /// The entry function.
    pub entry: Symbol,
    /// The idle choice.
    pub idle: Idle,
}

/// The startup unit: plain `LIR@1`, passes `verify_all` like any unit.
pub fn startup_unit(spec: &StartupSpec) -> LirUnit {
    todo!("IC-OBJ startup_unit")
}
