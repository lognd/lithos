//! Stage 9: the binary verifier (29.5.3). Takes the image, its annotation and the `mc` table; no
//! `Obj` and no backend id (AN1).

use quartzite_lir::Symbol;
use quartzite_mc::McTable;
use quartzite_obj::Annotation;

/// The causes of an AN3 refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An3 {
    /// An undecodable word.
    Undecodable,
    /// A branch that leaves a row other than at its end.
    BranchLeavesRow,
    /// A direct branch target that is no `block` start, no `veneer` start and no `calls` target.
    TargetNotAStart,
    /// A row whose last instruction does not match its `end`.
    EndMismatch,
    /// An indirect branch OB4 does not admit.
    IndirectBranch,
    /// A PC-relative load outside a `pool` row of the same function.
    PoolLoadOutsidePool,
    /// A branch into a `pool` or `pad` row.
    BranchIntoPoolOrPad,
}

/// The causes of an AN6 refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An6 {
    /// A loop whose header has no `bound` row.
    LoopWithoutBound,
    /// An irreducible graph.
    Irreducible,
    /// A `bound` on a block that heads no loop.
    BoundOnNonLoop,
}

/// The causes of an AN7 refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum An7 {
    /// sha256 of the image bytes is not `Annotation.image`.
    HashMismatch,
    /// The bytes are not an ELF image of the form 29.5.7 gives.
    NotElf,
}

/// One compiler defect stage 9 finds.
#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyDefect {
    /// An executable byte in no `blocks` row and no foreign extent (`Q94421 image_object_unprovenanced`).
    AN2 {
        /// The byte.
        addr: u64,
    },
    /// A decode or control-flow defect.
    AN3 {
        /// Where.
        addr: u64,
        /// Why.
        why: An3,
    },
    /// The frame read from the image differs from `frame_bytes`.
    AN4 {
        /// The function.
        func: Symbol,
        /// The frame read.
        read: u32,
        /// The frame stated.
        stated: u32,
    },
    /// A loop-shape defect.
    AN6 {
        /// The function.
        func: Symbol,
        /// Why.
        why: An6,
    },
    /// The image is not the one the annotation names, or cannot be read; the only defect of its
    /// run (no other rule is evaluated).
    AN7 {
        /// Why.
        why: An7,
    },
}

/// A verified image and what was trusted (AN5): what a grade line must name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedImage {
    /// The trusted rows.
    pub trusted_rows: Vec<Symbol>,
}

/// Stage 9 (AN2 to AN7).
///
/// # Errors
/// Every [`VerifyDefect`] found.
pub fn verify_image(
    elf: &[u8],
    ann: &Annotation,
    table: &McTable,
) -> Result<VerifiedImage, Vec<VerifyDefect>> {
    todo!("IC-OBJ verify_image")
}
