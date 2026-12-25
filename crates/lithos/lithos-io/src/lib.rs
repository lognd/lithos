//! `lithos-io` (layer L5): the single writer of every file: `derived/`, `.view`, `lithos.lock`, release records, store blobs.
//!
//! Specified by lithos 14.1 (interface contract IC-IO, task T17); its edges are the rows of lithos 14.2.2. Toolchain 0.1.
//! Frozen for slice 3 (decision N14-L428): [`Writer::new`] and [`Writer::write_artifact`]
//! (WP-IO, ticket ~41X9ES9); the other methods of the IC-IO block land with T17. Every write is temp and
//! rename, under `derived/` only, but for [`Writer::write_run_cache`] (the gitignored
//! `.lithos/run/`, added for `cup check`, decision N14-Q280).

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
        self.put(&derived_parts(rel)?, bytes)
    }

    /// Writes a published carry at `rel`, a workspace-relative path under `.lithos/run/`, the
    /// gitignored run cache (lithos 10.1, Publish): temp file beside it, then rename.
    ///
    /// # Errors
    /// [`IoError::Refused`] for a path outside `.lithos/run/`; [`IoError::Host`] when the host
    /// refuses.
    // frob:tests crates/lithos/lithos-io/tests/io.rs::the_run_cache_writer_writes_under_the_run_cache_only
    pub fn write_run_cache(&self, rel: &Path, bytes: &[u8]) -> Result<BlobRef, IoError> {
        self.put(&run_cache_parts(rel)?, bytes)
    }

    fn put(&self, parts: &[String], bytes: &[u8]) -> Result<BlobRef, IoError> {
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

    /// Writes a set of build outputs as one: every file of `set` is replaced, or none is
    /// (decision N14-L429; lithos 10.1, Outcomes without a code (2)). Each file is first written
    /// to a temporary beside its target; then each earlier file is moved aside and the
    /// temporary renamed into place. A failure at any step removes every temporary and puts
    /// every earlier file back, so the set on disk is the old one.
    ///
    /// # Errors
    /// [`IoError::Refused`] for a path outside `derived/` (nothing is written);
    /// [`IoError::Host`] when the host refuses a step, naming the path of that step.
    // frob:tests crates/lithos/lithos-io/tests/io.rs::a_set_whose_last_write_fails_replaces_no_file
    pub fn write_artifacts(&self, set: &[(&Path, &[u8])]) -> Result<Vec<BlobRef>, IoError> {
        struct Step {
            shown: String,
            target: PathBuf,
            temp: PathBuf,
            aside: PathBuf,
            moved: bool,
            placed: bool,
        }
        let mut steps = Vec::with_capacity(set.len());
        for (rel, _) in set {
            let parts = derived_parts(rel)?;
            let target = parts.iter().fold(self.root.clone(), |p, c| p.join(c));
            let dir = target.parent().unwrap_or(&self.root).to_path_buf();
            let name = parts.last().map_or("", String::as_str);
            let pid = std::process::id();
            steps.push(Step {
                shown: parts.join("/"),
                temp: dir.join(format!(".{name}.tmp-{pid}")),
                aside: dir.join(format!(".{name}.old-{pid}")),
                target,
                moved: false,
                placed: false,
            });
        }
        let undo = |steps: &[Step]| {
            for s in steps.iter().rev() {
                let _ = fs::remove_file(&s.temp);
                if s.placed {
                    let _ = fs::remove_file(&s.target);
                }
                if s.moved {
                    let _ = fs::rename(&s.aside, &s.target);
                }
            }
        };
        let fail = |steps: &[Step], k: usize, e: &std::io::Error| {
            undo(steps);
            IoError::Host {
                path: steps[k].shown.clone(),
                text: e.to_string(),
            }
        };
        for (k, (_, bytes)) in set.iter().enumerate() {
            let s = &steps[k];
            let written = s
                .target
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| {
                    fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&s.temp)
                })
                .and_then(|mut f| {
                    f.write_all(bytes)?;
                    f.sync_all()
                });
            if let Err(e) = written {
                return Err(fail(&steps, k, &e));
            }
        }
        for k in 0..steps.len() {
            if steps[k].target.is_file() {
                if let Err(e) = fs::rename(&steps[k].target, &steps[k].aside) {
                    return Err(fail(&steps, k, &e));
                }
                steps[k].moved = true;
            }
            if let Err(e) = fs::rename(&steps[k].temp, &steps[k].target) {
                return Err(fail(&steps, k, &e));
            }
            steps[k].placed = true;
        }
        for s in &steps {
            if s.moved {
                let _ = fs::remove_file(&s.aside);
            }
        }
        Ok(set
            .iter()
            .map(|(_, bytes)| BlobRef {
                sha256: sha256(bytes),
                bytes: bytes.len() as u64,
                uri: None,
            })
            .collect())
    }
}

/// The components of `rel` when it names a file under `derived/`: relative, every component a
/// plain name, the first `derived`, at least one name after it.
fn derived_parts(rel: &Path) -> Result<Vec<String>, IoError> {
    plain_parts(
        rel,
        &["derived"],
        "write_artifact writes under `derived/` only",
    )
}

/// The same for a file under `.lithos/run/`.
fn run_cache_parts(rel: &Path) -> Result<Vec<String>, IoError> {
    let why = "write_run_cache writes under `.lithos/run/` only";
    plain_parts(rel, &[".lithos", "run"], why)
}

/// The `/` the error text carries between components, whatever the host separator is.
const WIRE_SEP: &str = "/";

/// `rel` as the error text carries it: components joined by [`WIRE_SEP`], a root as a leading one.
fn wire_form(rel: &Path) -> String {
    let parts: Vec<String> = rel
        .components()
        .map(|c| match c {
            Component::RootDir => String::new(),
            other => other.as_os_str().to_string_lossy().into_owned(),
        })
        .collect();
    parts.join(WIRE_SEP)
}

/// The components of `rel` when it is plain and names a file under `under`.
fn plain_parts(rel: &Path, under: &[&str], outside: &str) -> Result<Vec<String>, IoError> {
    let shown: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let refuse = |why: &str| IoError::Refused {
        rel: wire_form(rel),
        why: why.to_owned(),
    };
    if rel.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(refuse(
            "not a plain workspace-relative path (absolute, `.` or `..`)",
        ));
    }
    if !shown
        .iter()
        .map(String::as_str)
        .take(under.len())
        .eq(under.iter().copied())
    {
        return Err(refuse(outside));
    }
    if shown.len() <= under.len() {
        return Err(refuse("names the directory itself, not a file under it"));
    }
    if shown.iter().any(|c| c.contains(['/', '\\', ':'])) {
        return Err(refuse("a path component holds a separator or `:`"));
    }
    Ok(shown)
}
