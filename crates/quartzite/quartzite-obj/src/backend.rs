//! The one backend interface, `LIR@1 -> Obj@1` (29.5 item 2; IC-OBJ stage 7).

use quartzite_lir::{LirUnit, Symbol, VerifiedBuild};
use quartzite_mc::McTable;

use crate::obj::Obj;

/// A backend failure; never a user diagnostic (the driver reports exit class 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendDefect {
    /// An operation or shape this backend does not lower yet.
    Unsupported(&'static str),
    /// An internal error.
    Internal(String),
}

/// A backend: `native(<arch>)` or `cc(<pin>)`.
pub trait Backend {
    /// `native(<arch>)` or `cc(<pin>)`.
    fn id(&self) -> Symbol;

    /// Lower one unit of a verified build (OB1 to OB7).
    ///
    /// # Errors
    /// [`BackendDefect`] when the unit cannot be lowered.
    fn lower(
        &self,
        build: &VerifiedBuild<'_>,
        unit: &LirUnit,
        table: &McTable,
    ) -> Result<Obj, BackendDefect>;
}
