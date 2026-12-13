//! Finding and loading the workspace (`docs/notes/slice3_plan.md` section 3.2; decisions
//! N14-L418, N14-L419, N14-L420, N14-L424). The only module of `qz` that reads a file; it writes
//! none.
//!
//! Package WP-W implements [`find_root`] and [`load_workspace`]; this file is their frozen stub.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use regolith_diag::Diagnostic;

/// A loaded workspace: the manifests and every file read, keyed by workspace-relative path with
/// `/` separators. The fields are the business of `workspace` and `select` only.
// Read by `load` and `select` (WP-W), which land after this stub.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct Loaded {
    /// The root directory.
    pub(crate) root: PathBuf,
    /// The root manifest.
    pub(crate) manifest: magnetite::Manifest,
    /// Each member, in `members` order: its relative path and its `[package]`.
    pub(crate) members: Vec<(String, magnetite::Package)>,
    /// Each `[dependencies]` path package read: its relative path and its `[package]`.
    pub(crate) packages: Vec<(String, magnetite::Package)>,
    /// Every file read, by workspace-relative path.
    pub(crate) files: BTreeMap<String, Vec<u8>>,
}

impl Loaded {
    /// The root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }
}

/// Why a workspace could not be loaded or a program selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadFailure {
    /// Registered codes only (`M00125 manifest_incomplete`, `M00104 argument_unresolved`,
    /// `M00117 package_version_unresolved`, `R26003 subject_unresolved`, ...).
    User(Vec<Diagnostic>),
    /// A manifest key or workspace shape of the 10.2 grammar the slice does not read, by name:
    /// a tool defect of class 3.
    Unsupported(String),
    /// The host would not read a file: class 2, `<binary>: io: <path>: <host text>` (N14-L427).
    Io(String),
}

/// The root of the workspace: the nearest of `start` and its ancestors whose `lithos.toml` holds
/// `[workspace]`.
///
/// # Errors
/// [`LoadFailure::User`] with `M00125 manifest_incomplete`, `span: null`, when there is none
/// (N14-L424); [`LoadFailure::Io`] for a file the host will not read.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn find_root(start: &Path) -> Result<PathBuf, LoadFailure> {
    let _ = start;
    todo!("WP-W")
}

/// Reads the root manifest, the member manifests, the member sources, the path packages and the
/// carries the sources `use`. Never writes.
///
/// # Errors
/// [`LoadFailure`] as its variants say.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
pub fn load_workspace(root: &Path) -> Result<Loaded, LoadFailure> {
    let _ = root;
    todo!("WP-W")
}
