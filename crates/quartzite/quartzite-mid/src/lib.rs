//! `quartzite-mid` (layer L6): quartzite stages 3 to 6. The context graph, then the `LIR@1` units of
//! a program and its generated runtime (lithos 14.4 IC-QZ; quartzite 29.1, 29.5.5).
//!
//! STUB (ticket ~HPVA0FK, decision N14-L412): every function is `todo!()`. This file holds `mod` lines and
//! re-exports only and no later package edits it; the frozen types are in `types.rs`. Depends on
//! `quartzite-front` and `quartzite-lir`, not on `quartzite-rt` or `quartzite-link`.
//!
//! Every function is pure in its arguments. A construct outside the slice subset is
//! [`MidDefect::Unsupported`], never a silent accept.

mod adc;
pub mod body;
mod count;
pub mod graph;
mod i2c;
mod lower;
mod pwm;
pub mod rt;
mod sensors;
mod shared;
mod spi;
mod types;
mod usart;

pub use graph::{Graph, context_graph};
pub use lower::{lower, lower_all};
pub use types::{
    BootPlan, Context, ContextKind, Lowered, MidDefect, MidFailure, Release, Taken,
    UNCHECKED_SLICE_2,
};
