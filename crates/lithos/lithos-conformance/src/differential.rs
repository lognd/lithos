//! The differential runner (lithos 11.11, Runner rule; CANON K80 Conformance).
//!
//! A differential case holds two workspaces `a/` and `b/` (`b` = `a` with the case's edit) and a
//! `golden.txt`. The runner copies the case to scratch, runs the check steps in both, builds each
//! member in both, and compares the loadable bytes of each image: `a` against `b` (a difference
//! is `R26345 erasure_violated`) and `a` against the golden hash recorded in `golden.txt`.
//! It fails closed: a missing golden file, a member with no golden line, a golden that is not
//! `sha256:<64 hex>`, a check or build that does not exit 0, a missing or unloadable image and
//! any hash difference are failures, never skips.
//!
//! `golden.txt`: one line per member, `<member> sha256:<hex>`; `#` starts a comment line. Each
//! golden is produced from the real build of `a/` (the build command is recorded in a comment
//! line of the file) and is the hash of the image's loadable bytes ([`crate::image`]).

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::image::image_hash;
use crate::runner::{Invocation, Invoker, Outcome, Scratch, copy_tree};

/// One member of the case workspace and how its image is built and found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The member name (a directory of the workspace).
    pub name: String,
    /// The build command line, program first.
    pub build: Vec<String>,
    /// The image the build writes, relative to the workspace root.
    pub image: PathBuf,
}

/// What a differential run executes in `a/` and in `b/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Check commands run first (exit 0 required; the stream is not compared), program first.
    pub checks: Vec<Vec<String>>,
    /// The members, in manifest order.
    pub members: Vec<Member>,
}

/// Parse `golden.txt`.
///
/// # Errors
/// A line that is not `<member> sha256:<64 lower-case hex>`, or a member listed twice.
pub fn parse_golden(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut out = BTreeMap::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let (Some(member), Some(hash), None) = (words.next(), words.next(), words.next()) else {
            return Err(format!("line {}: want `<member> sha256:<hex>`", n + 1));
        };
        let hex = hash.strip_prefix("sha256:").unwrap_or_default();
        if hex.len() != 64
            || !hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(format!("line {}: `{hash}` is not sha256:<64 hex>", n + 1));
        }
        if out.insert(member.to_owned(), hash.to_owned()).is_some() {
            return Err(format!("line {}: member `{member}` listed twice", n + 1));
        }
    }
    Ok(out)
}

fn invoke_ok(
    invoker: &dyn Invoker,
    words: &[String],
    cwd: PathBuf,
    env: &[(String, OsString)],
    what: &str,
) -> Result<(), String> {
    let Some((program, args)) = words.split_first() else {
        return Err(format!("{what}: empty command"));
    };
    let inv = Invocation {
        program: PathBuf::from(program),
        args: args.to_vec(),
        cwd,
        env: env.to_vec(),
    };
    match invoker.invoke(&inv) {
        Ok(raw) if raw.exit == Some(0) => Ok(()),
        Ok(raw) => Err(format!(
            "{what}: `{}` exited {:?}, want 0",
            words.join(" "),
            raw.exit
        )),
        Err(e) => Err(format!("{what}: `{}`: {e}", words.join(" "))),
    }
}

/// Run the plan over `case` (a directory holding `a/`, `b/` and `golden.txt`).
pub fn run_differential(
    case: &Path,
    plan: &Plan,
    env: &[(String, OsString)],
    invoker: &dyn Invoker,
) -> Outcome {
    let golden = match fs::read_to_string(case.join("golden.txt")) {
        Ok(t) => match parse_golden(&t) {
            Ok(g) => g,
            Err(e) => return Outcome::Fail(vec![format!("golden.txt: {e}")]),
        },
        Err(e) => {
            return Outcome::Fail(vec![format!(
                "golden.txt: {e}; a differential case needs the golden image hash of every member"
            )]);
        }
    };
    if plan.members.is_empty() {
        return Outcome::Fail(vec!["no member to build".to_owned()]);
    }
    let scratch = match Scratch::new() {
        Ok(s) => s,
        Err(e) => return Outcome::Fail(vec![format!("scratch directory: {e}")]),
    };
    let root = scratch.path().join("case");
    if let Err(e) = copy_tree(case, &root) {
        return Outcome::Fail(vec![format!("copying the case to scratch: {e}")]);
    }
    let mut fails = Vec::new();
    for side in ["a", "b"] {
        for check in &plan.checks {
            if let Err(e) = invoke_ok(
                invoker,
                check,
                root.join(side),
                env,
                &format!("{side}/ check"),
            ) {
                return Outcome::Fail(vec![e]);
            }
        }
    }
    for member in &plan.members {
        let mut hashes: Vec<(&str, String)> = Vec::new();
        for side in ["a", "b"] {
            let what = format!("{side}/ build {}", member.name);
            if let Err(e) = invoke_ok(invoker, &member.build, root.join(side), env, &what) {
                fails.push(e);
                continue;
            }
            let path = root.join(side).join(&member.image);
            match fs::read(&path)
                .map_err(|e| format!("{}: {e}", member.image.display()))
                .and_then(|bytes| image_hash(&bytes))
            {
                Ok(h) => hashes.push((side, h)),
                Err(e) => fails.push(format!("{what}: image: {e}")),
            }
        }
        let [(_, a), (_, b)] = hashes.as_slice() else {
            continue;
        };
        if a != b {
            fails.push(format!(
                "R26345 erasure_violated: member `{}` loadable bytes differ: a {a}, b {b}",
                member.name
            ));
        }
        match golden.get(&member.name) {
            None => fails.push(format!(
                "golden.txt has no line for member `{}`",
                member.name
            )),
            Some(g) if g != a => fails.push(format!(
                "member `{}` differs from its golden: built {a}, golden {g}",
                member.name
            )),
            Some(_) => {}
        }
    }
    if fails.is_empty() {
        Outcome::Pass
    } else {
        Outcome::Fail(fails)
    }
}

/// True when `dir` holds a `.qz` source (a quartzite member).
fn has_qz_source(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|e| {
        let p = e.path();
        if p.is_dir() {
            has_qz_source(&p)
        } else {
            p.extension().is_some_and(|x| x == "qz")
        }
    })
}

/// The plan of a stanza's case: `lithos check`, then `qz build [<variant>]` per quartzite member
/// of `a/lithos.toml` in manifest order.
///
/// # Errors
/// The reason this runner cannot run the case (the caller reports it as not run, never passed):
/// an edit it does not compare, a per-member `build` table, or a member that is not quartzite.
pub fn plan_for_case(
    case: &Path,
    edit: Option<&str>,
    verb: Option<&str>,
    per_member_build: bool,
    lithos: &Path,
) -> Result<Plan, String> {
    if edit == Some("e") {
        return Err("edit (e) builds `a/` once per flags entry; not implemented".to_owned());
    }
    if per_member_build {
        return Err("a per-member `build` table is not implemented".to_owned());
    }
    let variant = verb
        .and_then(|v| v.strip_prefix("build"))
        .map(str::trim)
        .filter(|v| !v.is_empty());
    let manifest = fs::read_to_string(case.join("a").join("lithos.toml"))
        .map_err(|e| format!("a/lithos.toml: {e}"))?;
    let manifest: toml::Table = manifest
        .parse()
        .map_err(|e| format!("a/lithos.toml: {e}"))?;
    let names: Vec<String> = manifest
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .ok_or_else(|| "a/lithos.toml has no [workspace] members".to_owned())?;
    let mut members = Vec::new();
    for name in names {
        if !has_qz_source(&case.join("a").join(&name)) {
            // A non-executing member is compared by canonical body (CANON K7); not implemented.
            if matches!(edit, Some("b" | "a_aliases")) {
                return Err(format!(
                    "member `{name}` is not quartzite: its canonical body is not compared yet"
                ));
            }
            continue;
        }
        let mut build = vec!["qz".to_owned(), "build".to_owned()];
        build.extend(variant.map(str::to_owned));
        let file = format!("@{}.elf", variant.unwrap_or("default"));
        members.push(Member {
            image: PathBuf::from("derived")
                .join("quartzite")
                .join(&name)
                .join(file),
            name,
            build,
        });
    }
    Ok(Plan {
        checks: vec![vec![
            lithos.to_string_lossy().into_owned(),
            "check".to_owned(),
        ]],
        members,
    })
}
