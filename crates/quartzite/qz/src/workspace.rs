//! Finding and loading the workspace (the slice 3 plan section 3.2; decisions
//! N14-L418, N14-L419, N14-L420, N14-L424). The only module of `qz` that reads a file; it writes
//! none.
//!
//! What is read: the root manifest; each `[dependencies]` path package's manifest and, for a
//! package whose `products` holds `quartzite`, every file under it (fact files are found by
//! content, N14-Q263); each member's manifest where it writes one (else it is inferred, N14-L432) and, for a
//! `quartzite` member, every `.qz` under it
//! outside `derived/` and `.lithos/` (N14-L329, N14-L420); each carry a source `use`s, at the 2.4
//! path under `derived/`, else under `.lithos/run/<member>/` (N14-L418). A carry found nowhere is
//! not an error here: `select` raises `R26003 subject_unresolved` at the `use` line.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use regolith_diag::{Code, Diagnostic, FixIt, Span};

/// A loaded workspace: the manifests and every file read, keyed by workspace-relative path with
/// `/` separators. The fields are the business of `workspace` and `select` only.
// Read by `load` and `select` (WP-W), which land after this stub.
#[allow(dead_code)] // `root` and `manifest` are kept for `run` (WP-Q3).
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

/// Why a workspace could not be loaded or a program selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadFailure {
    /// Registered codes only (`M00125 project_invalid`, `M00104 word_unknown`,
    /// `M00117 package_unknown`, `R26003 subject_unresolved`, ...).
    User(Vec<Diagnostic>),
    /// A manifest key or workspace shape of the 10.2 grammar the slice does not read, by name:
    /// a tool defect of class 3.
    Unsupported(String),
    /// The host would not read a file: class 2, `<binary>: io: <path>: <host text>` (N14-L427).
    /// The text is `<workspace-relative path>: <host text>`.
    Io(String),
}

const MANIFEST: &str = "lithos.toml";

/// Whether a workspace-relative path is a quartzite source: the extension `qz`, exactly (10.2).
pub(crate) fn is_qz(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "qz")
}

pub(crate) fn code(s: &str) -> Code {
    s.parse()
        .unwrap_or_else(|e| unreachable!("{s} is a code literal: {e:?}"))
}

/// A span of one line from `col`, `len` characters wide.
pub(crate) fn span_at(file: &str, line: usize, col: usize, len: usize) -> Span {
    let n = |x: usize| u32::try_from(x).unwrap_or(u32::MAX);
    Span {
        file: file.to_owned(),
        line: n(line),
        col: n(col),
        end_line: n(line),
        end_col: n(col + len.max(1)),
    }
}

/// The host's text for a failed read of the workspace file `rel`.
fn io(rel: &str, e: &std::io::Error) -> LoadFailure {
    LoadFailure::Io(format!("{rel}: {e}"))
}

/// Reads `root/rel`; `Ok(None)` when it does not exist (that case has its code, N14-L427).
fn read_opt(root: &Path, rel: &str) -> Result<Option<Vec<u8>>, LoadFailure> {
    match std::fs::read(root.join(rel)) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(rel, &e)),
    }
}

/// Whether a manifest's text holds a `[workspace]` table.
fn holds_workspace(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes)
        .lines()
        .any(|l| l.split('#').next().unwrap_or("").trim() == "[workspace]")
}

/// `M00125 project_invalid` for no workspace in or above the start (N14-L424).
fn no_workspace() -> LoadFailure {
    LoadFailure::User(vec![no_workspace_diag()])
}

fn no_workspace_diag() -> Diagnostic {
    Diagnostic::new(code("M00125"))
        .arg("file", MANIFEST)
        .arg("key", "[workspace]")
        .arg("line", "[workspace]")
        .fixit(FixIt {
            text: "run inside the workspace, or name it with `--workspace <dir>`".to_owned(),
            replace: None,
        })
}

/// The root of the workspace: the nearest of `start` and its ancestors whose `lithos.toml` holds
/// `[workspace]`.
///
/// # Errors
/// [`LoadFailure::User`] with `M00125 project_invalid`, `span: null`, when there is none
/// (N14-L424); [`LoadFailure::Io`] for a file the host will not read.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/workspace.rs::the_root_is_the_nearest_ancestor_with_a_workspace_table
// frob:tests crates/quartzite/qz/tests/workspace.rs::no_workspace_above_is_refused_as_h9_decides
pub fn find_root(start: &Path) -> Result<PathBuf, LoadFailure> {
    let start = std::path::absolute(start).unwrap_or_else(|_| start.to_path_buf());
    if !start.is_dir() {
        // `--workspace` at no directory (finding O3 of ~04Y1TJR).
        return Err(LoadFailure::User(vec![no_workspace_diag().note(format!(
            "the directory `{}` does not exist",
            start.display()
        ))]));
    }
    for dir in start.ancestors() {
        if let Some(b) = read_opt(dir, MANIFEST)?
            && holds_workspace(&b)
        {
            return Ok(dir.to_path_buf());
        }
    }
    Err(no_workspace())
}

/// One `use <product>:<subject>.<name>` of a source: its line, column and carry text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CarryUse {
    /// 1-based line of the `use`.
    pub line: usize,
    /// 1-based column of `<product>:`.
    pub col: usize,
    /// `<product>:<subject>.<name>` as written.
    pub text: String,
    /// The 2.4 path relative to a carry root: `<product>/<subject>.<name>.lart`.
    pub rel: String,
}

/// The carry `use` lines of a source (lithos 2.4; a `use` whose target holds `<product>:`).
pub(crate) fn carry_uses(bytes: &[u8]) -> Vec<CarryUse> {
    let text = String::from_utf8_lossy(bytes);
    let mut out = Vec::new();
    for (k, l) in text.lines().enumerate() {
        let body = l.split("//").next().unwrap_or("");
        let trimmed = body.trim_start();
        let Some(rest) = trimmed.strip_prefix("use ") else {
            continue;
        };
        let lead = body.len() - trimmed.len() + "use ".len();
        let rest_t = rest.trim_start();
        let col = lead + (rest.len() - rest_t.len()) + 1;
        let target: String = rest_t
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != ';')
            .collect();
        let Some((product, path)) = target.split_once(':') else {
            continue;
        };
        if product.is_empty() || path.is_empty() {
            continue;
        }
        out.push(CarryUse {
            line: k + 1,
            col,
            rel: format!("{product}/{path}.lart"),
            text: target,
        });
    }
    out
}

/// One name written in a path `use` (`use std.control.{pid};`): where it stands and what it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UsePart {
    /// 1-based line.
    pub line: usize,
    /// 1-based column of the part.
    pub col: usize,
    /// The part as written (`*` for a wildcard).
    pub text: String,
    /// Its place: 0 root package, 1 module, 2 onward the rest of the path; `None` for a name
    /// listed in braces or a wildcard.
    pub depth: Option<usize>,
}

/// The parts of every non-carry `use` of a source (lithos 3.6): the dotted path, then the braced
/// names or the wildcard. A `use` whose target holds `:` is a carry (see [`carry_uses`]).
pub(crate) fn path_uses(bytes: &[u8]) -> Vec<Vec<UsePart>> {
    let text = String::from_utf8_lossy(bytes);
    let mut out = Vec::new();
    for (k, l) in text.lines().enumerate() {
        let body = l.split("//").next().unwrap_or("");
        let trimmed = body.trim_start();
        let Some(rest) = trimmed.strip_prefix("use ") else {
            continue;
        };
        let stmt = rest.split(';').next().unwrap_or("");
        let base = body.len() - trimmed.len() + "use ".len();
        let stmt_t = stmt.trim_start();
        let base = base + (stmt.len() - stmt_t.len());
        let first = stmt_t.split_whitespace().next().unwrap_or("");
        if first.is_empty() || first.contains(':') {
            continue;
        }
        let chars: Vec<char> = stmt_t.chars().collect();
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let mut parts = Vec::new();
        let mut i = 0;
        let mut depth = 0;
        let at = |i: usize| base + chars[..i].iter().map(|c| c.len_utf8()).sum::<usize>() + 1;
        while i < chars.len() {
            let start = i;
            while i < chars.len() && ident(chars[i]) {
                i += 1;
            }
            if i == start {
                break;
            }
            parts.push(UsePart {
                line: k + 1,
                col: at(start),
                text: chars[start..i].iter().collect(),
                depth: Some(depth),
            });
            depth += 1;
            if chars.get(i) != Some(&'.') {
                break;
            }
            i += 1;
            if chars.get(i) == Some(&'*') {
                parts.push(UsePart {
                    line: k + 1,
                    col: at(i),
                    text: "*".to_owned(),
                    depth: None,
                });
                break;
            }
            if chars.get(i) == Some(&'{') {
                i += 1;
                while i < chars.len() && chars[i] != '}' {
                    let s = i;
                    while i < chars.len() && (ident(chars[i]) || chars[i] == '*') {
                        i += 1;
                    }
                    if i > s {
                        parts.push(UsePart {
                            line: k + 1,
                            col: at(s),
                            text: chars[s..i].iter().collect(),
                            depth: None,
                        });
                    } else {
                        i += 1;
                    }
                }
                break;
            }
        }
        if !parts.is_empty() {
            out.push(parts);
        }
    }
    out
}

/// Where a carry `rel` is looked for, in order (N14-L418).
pub(crate) fn carry_candidates(rel: &str, members: &[String]) -> Vec<String> {
    std::iter::once(format!("derived/{rel}"))
        .chain(members.iter().map(|m| {
            if m.is_empty() {
                format!(".lithos/run/{rel}")
            } else {
                format!(".lithos/run/{m}/{rel}")
            }
        }))
        .collect()
}

/// Every file under `root/rel`, recursively, as workspace-relative paths in sorted order;
/// `derived/` and `.lithos/` directories are passed over, as are the directories in `skip` and,
/// with `no_dot`, every directory whose name starts with `.` (the member `.`, N14-L433).
fn walk(
    root: &Path,
    rel: &str,
    skip: &[String],
    no_dot: bool,
    out: &mut Vec<String>,
) -> Result<(), LoadFailure> {
    let entries = std::fs::read_dir(root.join(rel)).map_err(|e| io(rel, &e))?;
    let mut names = Vec::new();
    for e in entries {
        let e = e.map_err(|x| io(rel, &x))?;
        let name = e.file_name().to_string_lossy().into_owned();
        let ty = e.file_type().map_err(|x| io(rel, &x))?;
        names.push((name, ty.is_dir()));
    }
    names.sort();
    for (name, is_dir) in names {
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if !is_dir {
            out.push(child);
        } else if name != "derived"
            && name != ".lithos"
            && !(no_dot && name.starts_with('.'))
            && !skip.contains(&child)
        {
            walk(root, &child, skip, no_dot, out)?;
        }
    }
    Ok(())
}

/// A path written in a manifest, normalized to `/` separators with no leading `./` or trailing `/`.
fn norm(p: &str) -> String {
    let p = p.replace('\\', "/");
    p.split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .collect::<Vec<_>>()
        .join("/")
}

/// The span of member `m`'s string in `members` of the root manifest (N14-L419), else line 1.
fn member_span(text: &str, m: &str) -> Span {
    let quoted = format!("\"{m}\"");
    let mut in_members = false;
    for (k, l) in text.lines().enumerate() {
        let t = l.trim_start();
        if t.starts_with("members") {
            in_members = true;
        }
        if in_members && let Some(c) = l.find(&quoted) {
            return span_at(MANIFEST, k + 1, c + 1, quoted.len());
        }
        if in_members && l.contains(']') {
            in_members = false;
        }
    }
    span_at(MANIFEST, 1, 1, 1)
}

/// A member directory's name (a relative path under the root; empty for the root itself).
fn leaf(dir: &str) -> &str {
    dir.rsplit('/').next().unwrap_or(dir)
}

/// The `[package]` of a member that writes none (10.2 Members; decisions N14-L432, N14-L433):
/// the directory's name, the products of the source extensions among `found`, the workspace
/// version.
fn infer_member(
    root: &Path,
    dir: &str,
    found: &[String],
    version: Option<&str>,
    at: Span,
) -> Result<magnetite::Package, Box<Diagnostic>> {
    let name = if dir.is_empty() {
        let real = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let own = real.file_name().map(|n| n.to_string_lossy().into_owned());
        magnetite::root_package_name(&own.unwrap_or_default())
    } else {
        leaf(dir).to_owned()
    };
    if !magnetite::is_package_name(&name) {
        return Err(Box::new(
            incomplete(
                MANIFEST,
                "a package name for this member",
                &format!(
                    "`{dir}/{MANIFEST}` holding `[package]` with `name`, `version` and `products`"
                ),
                at,
            )
            .note(format!(
                "`{name}` is not a package name (dotted lower snake segments, as `firmware`); \
                 rename the directory, or write `{dir}/{MANIFEST}` (lithos 10.2)"
            )),
        ));
    }
    let products = ["quartzite", "galena", "cuprite", "hematite", "fluorite"]
        .into_iter()
        .filter(|p| found.iter().any(|f| magnetite::product_of(f) == Some(*p)))
        .map(str::to_owned)
        .collect();
    Ok(magnetite::Package {
        name,
        version: version.unwrap_or("0.0.0").to_owned(),
        products,
        files: Vec::new(),
        unread: Vec::new(),
    })
}

/// The specification editions this toolchain accepts (lithos 10.2, N14-L382): 0.1.x accepts
/// `"0.1"` only, there being no earlier one.
const EDITIONS: &[&str] = &["0.1"];

/// The quartzite tier this toolchain carries: one per compiler per release (decision Q115).
const QUARTZITE_TIER: &str = "0";

/// `M00113 newer_release_needed` for a written tier the toolchain does not carry, at the value
/// (lithos 10.2; decision N14-L434).
fn tier_refused(tier: &str, at: Span) -> Diagnostic {
    Diagnostic::new(code("M00113"))
        .arg("tool", "qz")
        .arg("version", env!("CARGO_PKG_VERSION"))
        .arg("found", "none")
        .arg("pinned", format!("[quartzite] version {tier}"))
        .arg("expected", "(not read)")
        .span(at)
        .note(format!(
            "this toolchain carries quartzite tier `{QUARTZITE_TIER}`, the manifest says `{tier}`; \
             write `version = \"{QUARTZITE_TIER}\"`, or delete the line (lithos 10.2)"
        ))
}

/// `M00113 newer_release_needed` for a manifest `edition` this toolchain does not accept, at the
/// value, printing the edition and the accepted set (lithos 10.2; finding R8 of ~04Y1TJR).
fn edition_refused(edition: &str, text: &str) -> Diagnostic {
    let at = text
        .lines()
        .enumerate()
        .find(|(_, l)| l.trim_start().starts_with("edition"))
        .map_or_else(
            || span_at(MANIFEST, 1, 1, 1),
            |(k, l)| {
                let c = l.find('"').unwrap_or(0);
                span_at(MANIFEST, k + 1, c + 1, edition.len() + 2)
            },
        );
    let accepted: Vec<String> = EDITIONS.iter().map(|e| format!("`{e}`")).collect();
    Diagnostic::new(code("M00113"))
        .arg("tool", "qz")
        .arg("version", env!("CARGO_PKG_VERSION"))
        .arg("found", "none")
        .arg("pinned", format!("edition {edition}"))
        .arg("expected", "(not read)")
        .span(at)
        .note(format!(
            "the manifest's edition is `{edition}`; this toolchain accepts {} (lithos 10.2, \
             decision N14-L382); write `edition = \"0.1\"`",
            accepted.join(", ")
        ))
}

fn incomplete(file: &str, key: &str, line: &str, at: Span) -> Diagnostic {
    Diagnostic::new(code("M00125"))
        .arg("file", file)
        .arg("key", key)
        .arg("line", line)
        .span(at)
}

/// Reads the root manifest, the member manifests, the member sources, the path packages and the
/// carries the sources `use`. Never writes.
///
/// # Errors
/// [`LoadFailure`] as its variants say.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/workspace.rs::a_member_without_a_manifest_is_inferred
// frob:tests crates/quartzite/qz/tests/workspace.rs::a_member_that_cannot_be_inferred_is_m00125_at_its_entry
// frob:tests crates/quartzite/qz/tests/workspace.rs::the_root_as_sole_member_is_a_one_directory_project
// frob:tests crates/quartzite/qz/tests/workspace.rs::a_wrong_tier_is_m00113_and_an_absent_one_is_accepted
// frob:tests crates/quartzite/qz/tests/workspace.rs::an_absent_path_package_is_m00117
// frob:tests crates/quartzite/qz/tests/workspace.rs::a_manifest_key_the_slice_does_not_read_is_unsupported_naming_it
// frob:tests crates/quartzite/qz/tests/workspace.rs::every_path_is_workspace_relative_with_forward_slashes
#[allow(clippy::too_many_lines)]
pub fn load_workspace(root: &Path) -> Result<Loaded, LoadFailure> {
    let Some(top) = read_opt(root, MANIFEST)? else {
        return Err(no_workspace());
    };
    let manifest = magnetite::read_manifest(MANIFEST, &top).map_err(LoadFailure::User)?;
    if !EDITIONS.contains(&manifest.edition.as_str()) {
        return Err(LoadFailure::User(vec![edition_refused(
            &manifest.edition,
            &String::from_utf8_lossy(&top),
        )]));
    }
    if let Some((tier, at)) = manifest
        .products
        .iter()
        .filter(|t| t.product == "quartzite")
        .find_map(|t| t.version.as_ref())
        && tier != QUARTZITE_TIER
    {
        return Err(LoadFailure::User(vec![tier_refused(tier, at.clone())]));
    }
    if let Some((key, _)) = manifest.unread.first() {
        return Err(LoadFailure::Unsupported(format!("lithos.toml key `{key}`")));
    }
    let top_text = String::from_utf8_lossy(&top).into_owned();
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut diags = Vec::new();

    let mut packages = Vec::new();
    for dep in &manifest.dependencies {
        let Some(path) = &dep.path else {
            return Err(LoadFailure::Unsupported(format!(
                "dependency `{}` without a `path` (a std package)",
                dep.name
            )));
        };
        let dir = norm(path);
        if !root.join(&dir).is_dir() {
            diags.push(
                Diagnostic::new(code("M00117"))
                    .arg("package", dep.name.as_str())
                    .arg("version", dep.version.as_str())
                    .note(format!("`path = \"{path}\"` names no directory"))
                    .span(dep.span.clone()),
            );
            continue;
        }
        let rel = format!("{dir}/{MANIFEST}");
        let Some(b) = read_opt(root, &rel)? else {
            diags.push(incomplete(&rel, "[package]", "[package]", dep.span.clone()));
            continue;
        };
        let pkg = match magnetite::read_package(&rel, &b) {
            Ok(p) => p,
            Err(ds) => {
                diags.extend(ds);
                continue;
            }
        };
        if let Some((key, _)) = pkg.unread.first() {
            return Err(LoadFailure::Unsupported(format!("{rel} key `{key}`")));
        }
        if !pkg.files.is_empty() {
            return Err(LoadFailure::Unsupported(format!("{rel} key `files`")));
        }
        if pkg.products.iter().any(|p| p == "quartzite") {
            let mut found = Vec::new();
            walk(root, &dir, &[], false, &mut found)?;
            for f in found {
                if f == rel {
                    continue;
                }
                let bytes = read_opt(root, &f)?.unwrap_or_default();
                files.insert(f, bytes);
            }
        }
        packages.push((dir, pkg));
    }

    let package_dirs: Vec<String> = packages.iter().map(|(d, _)| d.clone()).collect();
    let mut members = Vec::new();
    for m in &manifest.members {
        let dir = norm(m);
        let at = member_span(&top_text, m);
        if !root.join(&dir).is_dir() {
            diags.push(
                incomplete(
                    MANIFEST,
                    "a directory for this member",
                    &format!("the directory `{m}`, or delete the entry"),
                    at,
                )
                .note(format!("`{m}` names no directory under the workspace root")),
            );
            continue;
        }
        // The member `.` is the root, whose `lithos.toml` is the workspace manifest.
        let rel = format!("{dir}/{MANIFEST}");
        let written = if dir.is_empty() {
            None
        } else {
            read_opt(root, &rel)?
        };
        let pkg = match written.map(|b| magnetite::read_package(&rel, &b)) {
            Some(Ok(p)) => Some(p),
            Some(Err(ds)) => {
                diags.extend(ds);
                continue;
            }
            None => None,
        };
        if let Some((key, _)) = pkg.as_ref().and_then(|p| p.unread.first()) {
            return Err(LoadFailure::Unsupported(format!("{rel} key `{key}`")));
        }
        let mut found = Vec::new();
        if dir.is_empty() {
            walk(root, "", &package_dirs, true, &mut found)?;
        } else {
            walk(root, &dir, &[], false, &mut found)?;
        }
        let pkg = match pkg {
            Some(p) => p,
            None => match infer_member(root, &dir, &found, manifest.version.as_deref(), at) {
                Ok(p) => p,
                Err(d) => {
                    diags.push(*d);
                    continue;
                }
            },
        };
        if pkg.products.iter().any(|p| p == "quartzite") {
            for f in found.into_iter().filter(|f| is_qz(f)) {
                let bytes = read_opt(root, &f)?.unwrap_or_default();
                files.insert(f, bytes);
            }
        }
        members.push((dir, pkg));
    }
    if !diags.is_empty() {
        return Err(LoadFailure::User(diags));
    }

    let member_dirs: Vec<String> = members.iter().map(|(d, _)| d.clone()).collect();
    let uses: Vec<String> = files
        .iter()
        .filter(|(p, _)| is_qz(p))
        .flat_map(|(_, b)| carry_uses(b))
        .map(|u| u.rel)
        .collect();
    for rel in uses {
        for cand in carry_candidates(&rel, &member_dirs) {
            if files.contains_key(&cand) {
                break;
            }
            if let Some(b) = read_opt(root, &cand)? {
                files.insert(cand, b);
                break;
            }
        }
    }

    Ok(Loaded {
        root: root.to_path_buf(),
        manifest,
        members,
        packages,
        files,
    })
}
