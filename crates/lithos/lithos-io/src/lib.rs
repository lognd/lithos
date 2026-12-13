//! `lithos-io` (layer L5): the single writer of every file: `derived/`, `.view`, `lithos.lock`, release records, store blobs.
//!
//! Specified by lithos 14.1 (interface contract IC-IO, task T17); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Frozen for slice 3 (decision N14-L428): [`Writer::new`] and [`Writer::write_artifact`], as
//! `todo!()` stubs; the other methods of the IC-IO block land with T17. Every write is temp and
//! rename, under `derived/` only.

use std::path::{Path, PathBuf};

pub use regolith_store::BlobRef;

/// The one writer of a workspace.
#[derive(Debug, Clone)]
pub struct Writer {
    root: PathBuf,
}

/// Why a write did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IoError {
    /// The caller asked for a path this method does not write (outside `derived/`, absolute, or
    /// holding `..`): a defect of the caller, exit class 3. Nothing was written.
    Refused {
        /// The path asked for, with `/` separators.
        rel: String,
        /// Why, in plain words.
        why: String,
    },
    /// The host would not write (permission, a full disk, a directory where a file belongs):
    /// exit class 2, printed `<binary>: io: <path>: <host text>` (decision N14-L427). An earlier
    /// file at the path is left whole.
    Host {
        /// The workspace-relative path, with `/` separators.
        path: String,
        /// The host's text.
        text: String,
    },
}

impl Writer {
    /// The writer of the workspace at `root`. Nothing is read or created.
    // frob:tests crates/lithos/lithos-io/tests/freeze.rs::the_slice_3_writer_is_the_frozen_one
    pub fn new(root: &Path) -> Writer {
        Writer {
            root: root.to_path_buf(),
        }
    }

    /// The workspace root this writer writes under.
    // frob:tests crates/lithos/lithos-io/tests/freeze.rs::the_slice_3_writer_is_the_frozen_one
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes a product build output (an image, the `LIR@1` text, an annotation) at `rel`, a
    /// workspace-relative path under `derived/`: temp file beside it, then rename.
    ///
    /// # Errors
    /// [`IoError::Refused`] for a path outside `derived/`; [`IoError::Host`] when the host refuses.
    // frob:tests crates/lithos/lithos-io/tests/freeze.rs::the_slice_3_writer_is_the_frozen_one
    pub fn write_artifact(&self, rel: &Path, bytes: &[u8]) -> Result<BlobRef, IoError> {
        let _ = (rel, bytes);
        todo!("WP-IO")
    }
}
