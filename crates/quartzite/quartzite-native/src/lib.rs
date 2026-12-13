//! `quartzite-native`: stage 7, the `native(<arch>)` backend (lithos 14.4 IC-OBJ; quartzite 29.5.2).
//!
//! First-party instruction selection, register allocation and encoding from the `mc` tables. Takes a
//! `VerifiedBuild` only. [`Backend`] and [`BackendDefect`] live in `quartzite-obj` (see its crate doc)
//! and are re-exported here.
//!
//! STUB (ticket ~ST200V7): [`native_thumb`] returns a backend whose `lower` is `todo!()`.
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

use quartzite_lir::{LirUnit, Symbol, VerifiedBuild};
use quartzite_mc::McTable;
use quartzite_obj::Obj;
pub use quartzite_obj::{Backend, BackendDefect};

/// The Thumb backend, `native(thumb)`.
#[derive(Debug, Clone, Copy, Default)]
struct NativeThumb;

impl Backend for NativeThumb {
    fn id(&self) -> Symbol {
        todo!("IC-OBJ native_thumb id")
    }

    fn lower(
        &self,
        build: &VerifiedBuild<'_>,
        unit: &LirUnit,
        table: &McTable,
    ) -> Result<Obj, BackendDefect> {
        todo!("IC-OBJ native_thumb lower")
    }
}

/// The Thumb backend (ARMv7E-M integer code in slice 1).
pub fn native_thumb() -> impl Backend {
    NativeThumb
}
