//! `gc_plan`: what may be deleted. Deleting is `lithos_io::Writer::apply_gc`.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use regolith_hash::Sha256;

/// One blob a gc may delete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GcBlob {
    /// The hash that names the blob.
    pub sha256: Sha256,
    /// Its size on disk.
    pub bytes: u64,
    /// Its path, `Store::path_of(sha256)`.
    pub path: PathBuf,
}

/// The unpinned blobs of a store, in hash order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GcPlan {
    blobs: Vec<GcBlob>,
}

impl GcPlan {
    /// The blobs to delete.
    pub fn blobs(&self) -> &[GcBlob] {
        &self.blobs
    }
}

/// The plan for the store directory `root`.
pub(crate) fn plan(root: &Path, pinned: &HashSet<Sha256>) -> GcPlan {
    let Ok(entries) = fs::read_dir(root) else {
        return GcPlan::default();
    };
    let mut blobs: Vec<GcBlob> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let name = name.to_str()?;
            // `from_hex` also takes the `sha256:` spelling; a file name is the bare hex.
            let sha256 = (name.len() == 64).then(|| Sha256::from_hex(name).ok())??;
            // `DirEntry::metadata` does not follow links.
            let meta = entry.metadata().ok()?;
            (meta.is_file() && !pinned.contains(&sha256)).then(|| GcBlob {
                sha256,
                bytes: meta.len(),
                path: entry.path(),
            })
        })
        .collect();
    blobs.sort_by_key(|b| b.sha256);
    GcPlan { blobs }
}
