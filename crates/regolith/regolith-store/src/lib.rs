//! `regolith-store` (layer L2): the content-addressed blob store `.lithos/store` and `gc` with
//! the CANON K21 pin rule.
//!
//! Specified by lithos 4.10 and 14.1 (interface contract IC-STORE, task T06); its edges are the
//! rows of lithos 14.2.2. Toolchain 0.1.
//!
//! A blob is named by its hash only. The one path this crate reads is `<root>/<64 hex>`, built
//! from a [`Sha256`], so no input text reaches a path; a `uri` is a hint that is never opened,
//! and nothing is fetched from the remote. This crate opens no file for writing (N14-L217):
//! `lithos-io` writes at [`Store::path_of`] and deletes what [`Store::gc_plan`] lists.

mod error;
mod gc;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use error::StoreError;
pub use gc::{GcBlob, GcPlan};
use regolith_hash::{Sha256, sha256};

/// A URI as written in a blob ref or in `[store] remote`. It is a hint, never an identity
/// (CANON K21), and is carried verbatim.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Uri(String);

impl Uri {
    /// The URI `text`, unchecked.
    pub fn new(text: impl Into<String>) -> Uri {
        Uri(text.into())
    }

    /// The text as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A blob ref `{ sha256, bytes, uri }` (CANON K21).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BlobRef {
    /// The SHA-256 of the blob: its name and identity.
    pub sha256: Sha256,
    /// The length of the blob in bytes.
    pub bytes: u64,
    /// Where a copy may be found.
    pub uri: Option<Uri>,
}

/// The blob store of one workspace.
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
    remote: Option<Uri>,
}

impl Store {
    /// The store whose directory is `root` (the workspace's `.lithos/store`), with the lock's
    /// `[store] remote`. Nothing is read or created.
    pub fn new(root: impl Into<PathBuf>, remote: Option<Uri>) -> Store {
        Store {
            root: root.into(),
            remote,
        }
    }

    /// The store directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The `[store] remote`, if the lock states one.
    pub fn remote(&self) -> Option<&Uri> {
        self.remote.as_ref()
    }

    /// Where the blob `h` lives, and where `lithos_io::Writer::put_blob` writes it.
    pub fn path_of(&self, h: &Sha256) -> PathBuf {
        self.root.join(h.to_hex())
    }

    /// The bytes of `r`, verified against its hash and length. Only a regular file in the slot
    /// is read: a symlink could lead out of the store, so it counts as absent.
    ///
    /// # Errors
    /// [`StoreError::Missing`] (`M00106`) when the slot holds no readable regular file;
    /// [`StoreError::HashMismatch`] or [`StoreError::SizeMismatch`] (`M00118`) when its bytes
    /// are not the cited ones. No bytes are returned with an error.
    pub fn get(&self, r: &BlobRef) -> Result<Vec<u8>, StoreError> {
        let path = self.path_of(&r.sha256);
        let bytes = read_regular(&path).map_err(|e| StoreError::Missing {
            sha256: r.sha256,
            reason: e.to_string(),
        })?;
        let found = sha256(&bytes);
        if found != r.sha256 {
            return Err(StoreError::HashMismatch {
                cited: r.sha256,
                found,
                uri: r.uri.clone(),
            });
        }
        let len = bytes.len() as u64;
        if len != r.bytes {
            return Err(StoreError::SizeMismatch {
                sha256: r.sha256,
                cited: r.bytes,
                found: len,
            });
        }
        Ok(bytes)
    }

    /// The blobs `lithos gc` may delete: every stored blob not in `pinned`, in hash order. A
    /// member of `pinned` is never listed (K21); the caller fills `pinned` from every spent set
    /// and retire row. Entries that are not a regular file named by 64 lower-case hex digits are
    /// not blobs and are never listed; an unreadable store lists nothing.
    pub fn gc_plan(&self, pinned: &std::collections::HashSet<Sha256>) -> GcPlan {
        gc::plan(&self.root, pinned)
    }
}

/// Read `path` only if it is itself a regular file (not a link, directory or device).
fn read_regular(path: &Path) -> io::Result<Vec<u8>> {
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(io::Error::other("not a regular file"));
    }
    fs::read(path)
}
