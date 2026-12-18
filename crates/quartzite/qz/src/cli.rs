//! The command line of slice 3 (plan section 3.1; decisions N14-L421,
//! N14-L425, N14-L428). Pure: reads no file and no environment.

use regolith_diag::{Code, Diagnostic, FixIt};

/// The verb of one invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verb {
    /// `qz check`: stages 0 to 3; writes no file.
    Check,
    /// `qz build [<variant>]`: stages 0 to 9; writes the artifacts of N14-L422.
    Build {
        /// The variant named, if any.
        variant: Option<String>,
    },
    /// `qz --version` (N14-L425).
    Version,
}

/// `--format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// The text form of lithos 10.1 (the default).
    Text,
    /// `--format json`: one object per diagnostic, then one summary.
    Json,
}

/// One parsed invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The verb.
    pub verb: Verb,
    /// The output form.
    pub format: Format,
    /// `--workspace <dir>`, as written.
    pub workspace: Option<String>,
    /// `--deny-unchecked`: refuse any item the run reports unchecked, `M00129` (N14-L502).
    pub deny_unchecked: bool,
}

/// Why a command line was not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgFailure {
    /// Outside the 10.1 grammar: `M00104 argument_unresolved`, class 1, `span: null` (N14-L421).
    User(Vec<Diagnostic>),
    /// In the 10.1 grammar and not built by this toolchain (`--release`, `--depfile`, `--format
    /// records`, `flash`, ...): a tool defect of class 3 naming it.
    Unsupported(String),
}

/// The verbs `parse_args` builds; `test` is read by the runner in `lib.rs`, which swaps it for `check`.
const VERBS: [&str; 2] = ["check", "build"];
/// The verbs of the 10.1 `qz` grammar `parse_args` refuses by name (`test` is then routed to the runner).
const UNBUILT_VERBS: [&str; 8] = [
    "flash", "test", "pin", "show", "explain", "profile", "accept", "bind",
];
/// The flags this slice builds.
const FLAGS: [&str; 4] = ["--format", "--workspace", "--version", "--deny-unchecked"];
/// The flags of the 10.1 grammar this slice does not build (`--release` has its own row).
const UNBUILT_FLAGS: [&str; 5] = [
    "--depfile",
    "--member",
    "--carries",
    "--as-of",
    "--inject-defect",
];
/// The `--format` values this slice prints.
const FORMATS: [&str; 2] = ["text", "json"];

fn code(s: &str) -> Code {
    s.parse()
        .unwrap_or_else(|e| unreachable!("{s} is a code literal: {e:?}"))
}

/// Optimal string alignment distance (one transposition counts one edit).
fn osa(left: &str, right: &str) -> usize {
    let (l, r): (Vec<char>, Vec<char>) = (left.chars().collect(), right.chars().collect());
    let width = r.len() + 1;
    let mut dist = vec![0usize; (l.len() + 1) * width];
    for i in 0..=l.len() {
        dist[i * width] = i;
    }
    for (j, cell) in dist.iter_mut().enumerate().take(width) {
        *cell = j;
    }
    for i in 1..=l.len() {
        for j in 1..=r.len() {
            let cost = usize::from(l[i - 1] != r[j - 1]);
            let mut best = (dist[(i - 1) * width + j] + 1)
                .min(dist[i * width + j - 1] + 1)
                .min(dist[(i - 1) * width + j - 1] + cost);
            if i > 1 && j > 1 && l[i - 1] == r[j - 2] && l[i - 2] == r[j - 1] {
                best = best.min(dist[(i - 2) * width + j - 2] + 1);
            }
            dist[i * width + j] = best;
        }
    }
    dist[l.len() * width + r.len()]
}

/// The candidates at the least distance from `word`, when that distance is a misspelling's.
fn nearest<'a>(word: &str, candidates: &[&'a str]) -> Vec<&'a str> {
    let best = candidates.iter().map(|c| osa(word, c)).min().unwrap_or(0);
    let limit = 2.max(word.chars().count() / 3);
    if best > limit {
        return Vec::new();
    }
    candidates
        .iter()
        .copied()
        .filter(|c| osa(word, c) == best)
        .collect()
}

fn quoted(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// `M00104 argument_unresolved`, `span: null`, the fix-it naming what to write instead.
fn unresolved(what: String, fix: String) -> ArgFailure {
    ArgFailure::User(vec![Diagnostic::new(code("M00104")).note(what).fixit(
        FixIt {
            text: fix,
            replace: None,
        },
    )])
}

/// A word that is no name of `names`: the nearest names, or every name when none is near.
fn unknown(kind: &str, word: &str, names: &[&str]) -> ArgFailure {
    let near = nearest(word, names);
    let fix = if near.is_empty() {
        format!("the {kind}s are {}", quoted(names))
    } else {
        format!("did you mean {}", quoted(&near))
    };
    unresolved(format!("`{word}` is no {kind} of `qz`"), fix)
}

/// `--release` in a build that is not an install (N14-L425).
fn release_refused() -> ArgFailure {
    ArgFailure::User(vec![
        Diagnostic::new(code("M00113"))
            .arg("tool", "qz")
            .arg("version", env!("CARGO_PKG_VERSION"))
            .arg("found", "none")
            .arg("pinned", "(not read)")
            .arg("expected", "(not read)")
            .note(
                "this `qz` is not run from an extracted release tree (`build=none`), so it equals \
                 no `[toolchain]` pin and refuses `--release` (decision N14-L425)",
            ),
    ])
}

/// A flag written twice, or in the `--flag=value` form (finding O2 of ~04Y1TJR).
fn flag_form<'a>(a: &'a str, seen: &mut Vec<&'a str>) -> Result<(), ArgFailure> {
    if FLAGS.contains(&a) && seen.contains(&a) {
        return Err(unresolved(
            format!("`{a}` written twice"),
            format!("write `{a}` once"),
        ));
    }
    seen.push(a);
    if let Some((flag, v)) = a.split_once('=')
        && FLAGS.contains(&flag)
    {
        return Err(unresolved(
            format!("`{a}` is no flag of `qz`"),
            format!("write `{flag} {v}`"),
        ));
    }
    Ok(())
}

/// The value after a flag, or the refusal for a flag without its value.
fn value<'a>(
    it: &mut std::slice::Iter<'a, String>,
    flag: &str,
    hint: &str,
) -> Result<&'a str, ArgFailure> {
    match it.next() {
        Some(v) if !v.starts_with("--") => Ok(v.as_str()),
        _ => Err(unresolved(
            format!("`{flag}` has no value"),
            format!("write `{flag} {hint}`"),
        )),
    }
}

/// Parses `argv` (without the binary name).
///
/// # Errors
/// [`ArgFailure::User`] for an argument outside the grammar; [`ArgFailure::Unsupported`] for a
/// verb or flag of the grammar the slice does not build.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/cli_args.rs::the_slice_command_lines_parse
// frob:tests crates/quartzite/qz/tests/cli_args.rs::a_verb_or_flag_the_slice_does_not_build_is_unsupported_naming_it
// frob:tests crates/quartzite/qz/tests/cli_args.rs::an_argument_outside_the_grammar_is_refused_as_h6_decides
// frob:doc docs/using_qz.md#verbs-and-flags
pub fn parse_args(argv: &[String]) -> Result<Args, ArgFailure> {
    let mut verb: Option<Verb> = None;
    let mut version = false;
    let mut format = Format::Text;
    let mut workspace = None;
    let mut deny_unchecked = false;
    let mut seen: Vec<&str> = Vec::new();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        let a = a.as_str();
        if a.starts_with("--") {
            flag_form(a, &mut seen)?;
            match a {
                "--format" => {
                    format = match value(&mut it, a, "text|json")? {
                        "text" => Format::Text,
                        "json" => Format::Json,
                        "records" => {
                            return Err(ArgFailure::Unsupported("--format records".into()));
                        }
                        v => return Err(unknown("`--format` value", v, &FORMATS)),
                    };
                }
                "--workspace" => workspace = Some(value(&mut it, a, "<dir>")?.to_owned()),
                "--version" => version = true,
                "--deny-unchecked" => deny_unchecked = true,
                "--release" => return Err(release_refused()),
                f if UNBUILT_FLAGS.contains(&f) => return Err(ArgFailure::Unsupported(f.into())),
                f => {
                    let all: Vec<&str> = FLAGS
                        .iter()
                        .chain(&UNBUILT_FLAGS)
                        .chain(&["--release"])
                        .copied()
                        .collect();
                    return Err(unknown("flag", f, &all));
                }
            }
            continue;
        }
        match &mut verb {
            None => {
                verb = Some(match a {
                    "check" => Verb::Check,
                    "build" => Verb::Build { variant: None },
                    v if UNBUILT_VERBS.contains(&v) => {
                        return Err(ArgFailure::Unsupported(v.into()));
                    }
                    v => {
                        let all: Vec<&str> = VERBS.iter().chain(&UNBUILT_VERBS).copied().collect();
                        return Err(unknown("verb", v, &all));
                    }
                });
            }
            Some(Verb::Build { variant: v @ None }) => *v = Some(a.to_owned()),
            Some(Verb::Build {
                variant: Some(first),
            }) => {
                return Err(unresolved(
                    format!("`build` takes one variant; `{first}` and `{a}` are two"),
                    format!("drop `{a}`"),
                ));
            }
            Some(_) => {
                return Err(unresolved(
                    format!("`check` takes no variant; `{a}` is an extra argument"),
                    format!("drop `{a}`"),
                ));
            }
        }
    }
    if version && deny_unchecked {
        return Err(unresolved(
            "`--version` takes no `--deny-unchecked`".into(),
            "write `qz --version` alone".into(),
        ));
    }
    let verb = match (verb, version) {
        (None, true) => Verb::Version,
        (Some(v), false) => v,
        (Some(_), true) => {
            return Err(unresolved(
                "`--version` takes no verb".into(),
                "write `qz --version` alone".into(),
            ));
        }
        (None, false) => {
            return Err(unresolved(
                "no verb".into(),
                format!("write one of {}", quoted(&VERBS)),
            ));
        }
    };
    Ok(Args {
        verb,
        format,
        workspace,
        deny_unchecked,
    })
}
