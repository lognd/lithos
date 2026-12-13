//! `lithos-io` (layer L5): the single writer of every file: `derived/`, `.view`, `lithos.lock`, release records, store blobs.
//!
//! Specified by lithos 14.1 (interface contract IC-IO, task T17); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Frozen for slice 3 (decision N14-L428): [`Writer::new`] and [`Writer::write_artifact`]
//! (WP-IO, ticket ~41X9ES9); the other methods of the IC-IO block land with T17. Every write is temp and
//! rename, under `derived/` only.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use regolith_hash::sha256;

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
        let parts = derived_parts(rel)?;
        let shown = parts.join("/");
        let host = |e: &std::io::Error| IoError::Host {
            path: shown.clone(),
            text: e.to_string(),
        };
        let target = parts.iter().fold(self.root.clone(), |p, c| p.join(c));
        let dir = target.parent().unwrap_or(&self.root);
        fs::create_dir_all(dir).map_err(|e| host(&e))?;
        let name = parts.last().map_or("", String::as_str);
        let temp = dir.join(format!(".{name}.tmp-{}", std::process::id()));
        let written = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .and_then(|mut f| {
                f.write_all(bytes)?;
                f.sync_all()
            })
            .and_then(|()| fs::rename(&temp, &target));
        if let Err(e) = written {
            let _ = fs::remove_file(&temp);
            return Err(host(&e));
        }
        Ok(BlobRef {
            sha256: sha256(bytes),
            bytes: bytes.len() as u64,
            uri: None,
        })
    }
}

/// The components of `rel` when it names a file under `derived/`: relative, every component a
/// plain name, the first `derived`, at least one name after it.
fn derived_parts(rel: &Path) -> Result<Vec<String>, IoError> {
    let shown: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let refuse = |why: &str| IoError::Refused {
        rel: rel.to_string_lossy().replace('\\', "/"),
        why: why.to_owned(),
    };
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(refuse(
            "not a plain workspace-relative path (absolute, `.` or `..`)",
        ));
    }
    if shown.first().map(String::as_str) != Some("derived") {
        return Err(refuse("write_artifact writes under `derived/` only"));
    }
    if shown.len() < 2 {
        return Err(refuse("names `derived/` itself, not a file under it"));
    }
    if shown.iter().any(|c| c.contains(['/', '\\', ':'])) {
        return Err(refuse("a path component holds a separator or `:`"));
    }
    Ok(shown)
}
