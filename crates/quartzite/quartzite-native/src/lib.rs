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
//! and `addr` values come from a literal pool (a `pool` row, behind a `pad` row) at the end of the
//! function, or, when a load would pass `ldr_pc`'s reach of 1020 bytes, from an island between two
//! operations that a `b` jumps over. A multiply or a divide is emitted when the architecture file's `instructions` record
//! has its row, with the interpreter's zero-divisor and overflow traps tested in the code (D9).
//! An operation slice 1 has no shape for is refused with
//! [`BackendDefect::Unsupported`], naming it.

mod thumb;

use quartzite_lir::{LirUnit, Symbol, VerifiedBuild};
use quartzite_mc::McTable;
use quartzite_obj::Obj;
pub use quartzite_obj::{Backend, BackendDefect, InstructionRow};

/// The Thumb backend, `native(thumbv7em)`, with the optional instruction rows its core has.
#[derive(Debug, Clone, Default)]
struct NativeThumb {
    instrs: thumb::Instrs,
}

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
        thumb::lower_unit(unit, table, &self.instrs)
    }

    fn with_instructions(&self, rows: &[InstructionRow]) -> Option<Box<dyn Backend>> {
        Some(Box::new(NativeThumb::with(rows)))
    }
}

/// The Thumb backend (ARMv7E-M integer code in slice 1), for a core with no optional instruction
/// row: a multiply or a divide is `Q07009 hardware_absent`.
pub fn native_thumb() -> impl Backend {
    NativeThumb::default()
}

/// The Thumb backend for a core whose architecture file states `rows` (16.1b `instructions`): a
/// multiply or a divide is emitted only where its row is stated (D9).
pub fn native_thumb_with(rows: &[InstructionRow]) -> impl Backend + use<> {
    NativeThumb::with(rows)
}

impl NativeThumb {
    fn with(rows: &[InstructionRow]) -> NativeThumb {
        NativeThumb {
            instrs: thumb::Instrs::new(
                rows.iter()
                    .map(|r| (r.row.as_str().to_owned(), r.cycles_lo, r.cycles_hi)),
            ),
        }
    }
}
