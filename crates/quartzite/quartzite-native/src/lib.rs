//! `quartzite-native`: stage 7, the `native(<arch>)` backend (lithos 14.4 IC-OBJ; quartzite 29.5.2).
//!
//! First-party instruction selection, register allocation and encoding from the `mc` tables. Takes a
//! `VerifiedBuild` only. [`Backend`] and [`BackendDefect`] live in `quartzite-obj` (see its crate doc)
//! and are re-exported here.
//!
//! Slice 1 lowering (simple and correct first, no optimisation): every value of a function lives in
//! its own 4-byte stack slot; each operation loads its operands into `r0`..`r3`, computes, and stores
//! its result. A narrow integer (`i1 i8 i16`) is kept zero-extended in its slot. Compares and `select`
//! are branch-free, so every direct branch targets the start of a `LIR@1` block. Constants above 255
//! and `addr` values come from a literal pool at the end of the function (a `pool` row, behind a
//! `pad` row). An operation slice 1 has no shape for is refused with
//! [`BackendDefect::Unsupported`], naming it.

mod thumb;

use quartzite_lir::{LirUnit, Symbol, VerifiedBuild};
use quartzite_mc::McTable;
use quartzite_obj::Obj;
pub use quartzite_obj::{Backend, BackendDefect};

/// The Thumb backend, `native(thumbv7em)`.
#[derive(Debug, Clone, Copy, Default)]
struct NativeThumb;

impl Backend for NativeThumb {
    fn id(&self) -> Symbol {
        Symbol::new(format!("native({})", thumb::ARCH))
    }

    fn lower(
        &self,
        _build: &VerifiedBuild<'_>,
        unit: &LirUnit,
        table: &McTable,
    ) -> Result<Obj, BackendDefect> {
        thumb::lower_unit(unit, table)
    }
}

/// The Thumb backend (ARMv7E-M integer code in slice 1).
pub fn native_thumb() -> impl Backend {
    NativeThumb
}
