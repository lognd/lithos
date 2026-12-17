//! `regolith-structured` (layer L3): unit-carrying vectors and matrices, the structure lattice, Lie groups, the frames forest.
//!
//! Specified by lithos 14.1 (interface contract IC-STRUCT, task T31); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Implemented so far: the unit-free dense matrix `Mat<T>` (moved down from `regolith-profile`, which re-exports it).

mod mat;

pub use mat::{Mat, MatError};
