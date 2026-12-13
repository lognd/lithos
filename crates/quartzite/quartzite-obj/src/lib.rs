//! `quartzite-obj`: the `Obj@1` record, the image annotation and their canonical JSON (lithos 14.4
//! IC-OBJ; quartzite 29.5.2, 29.5.3, 29.5.7 Record encoding).
//!
//! Also the backend interface [`Backend`] and [`BackendDefect`]: IC-OBJ prints them under
//! `quartzite-native`, but the test-only `cc` backend (in `quartzite-emit`, feature `cc_oracle`) must
//! implement the same trait and the two backends may not depend on each other, so the trait lives here
//! with the record it returns and `quartzite-native` re-exports it (placement is IP-10; ticket ~ST200V7).
//!
//! STUB (ticket ~ST200V7): every function is `todo!()`.
// Stub crate: parameters of `todo!()` bodies are unused until the code lands.
#![allow(unused_variables)]

mod annotation;
mod backend;
mod obj;

pub use annotation::{
    AnnBlock, AnnBound, AnnCall, AnnContract, AnnFn, AnnLine, AnnRowKind, AnnWindow, Annotation,
    annotation_from_json, annotation_to_json,
};
pub use backend::{Backend, BackendDefect};
pub use obj::{
    Binding, BlockEnd, BlockRow, CallRow, ContractSite, FrameRow, LineRow, Obj, ObjReloc, ObjRule,
    ObjSection, ObjSymbol, ObjWindow, Provenance, RowKind, SectionContents, SymKind, obj_from_json,
    obj_to_json, validate_obj,
};
pub use quartzite_lir::{BoundKind, SectionKind, SpanPos, Symbol, WindowKind};
pub use regolith_hash::Sha256;
