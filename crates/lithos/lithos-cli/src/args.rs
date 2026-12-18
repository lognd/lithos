//! The command line of lithos 10.1: the global flags and the verb table.
//!
//! Every argument outside the grammar is `M00104 argument_unresolved` (decision N14-L421): an
//! unknown verb or flag, a flag without its value, a flag written twice, `--flag=value`, no verb.
//! Numbers and dates are never parsed here: a value is the text the user wrote.

use regolith_diag::{Code, Diagnostic, FixIt};

/// `--format text | json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// Human text (the default).
    Text,
    /// One JSON object per line.
    Json,
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `--version`.
    Version,
    /// A verb of the verb index.
    Verb {
        /// The verb word.
        verb: String,
        /// The sub-verb (`key new`, `bench plan`), when the verb has them.
        sub: Option<String>,
        /// Every flag past the verb, with its value text when it takes one, in order.
        flags: Vec<(String, Option<String>)>,
        /// Every other word past the verb, as written.
        positionals: Vec<String>,
    },
}

/// A parsed command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Args {
    /// The command.
    pub command: Command,
    /// The output format.
    pub format: Format,
    /// `--workspace <dir>`, as written.
    pub workspace: Option<String>,
}

/// One verb of the grammar: its sub-verbs (a word is required when the list is not empty) and its
/// flags, each `(name, takes_value)`.
struct VerbSpec {
    name: &'static str,
    subs: &'static [&'static str],
    flags: &'static [(&'static str, bool)],
}

const fn v(
    name: &'static str,
    subs: &'static [&'static str],
    flags: &'static [(&'static str, bool)],
) -> VerbSpec {
    VerbSpec { name, subs, flags }
}

/// The verb table, from the synopsis rows of lithos 10.1.
const VERBS: &[VerbSpec] = &[
    v("init", &[], &[("--member", true), ("--product", true)]),
    v(
        "check",
        &[],
        &[
            ("--release", false),
            ("--readonly", false),
            ("--ladder", false),
            ("--deny-unchecked", false),
            ("--as-of", true),
        ],
    ),
    v(
        "derive",
        &[],
        &[
            ("--stale", false),
            ("--dry-run", false),
            ("--relock", false),
        ],
    ),
    v("lock", &[], &[]),
    v("unlock", &[], &[]),
    v(
        "update",
        &[],
        &[("--verified-against", true), ("--release", false)],
    ),
    v("sync", &[], &[]),
    v("fmt", &[], &[("--check", false), ("--expand", false)]),
    v("fix", &[], &[("--decide", false), ("--dry-run", false)]),
    v(
        "show",
        &[],
        &[("--pack", false), ("--expiring", false), ("--keys", false)],
    ),
    v("explain", &[], &[("--near", true)]),
    v("why", &[], &[]),
    v("view", &[], &[]),
    v("diff", &[], &[("--with", true)]),
    v("key", &["new"], &[]),
    v(
        "seal",
        &[],
        &[("--by", true), ("--because", true), ("--expires", true)],
    ),
    v(
        "adopt",
        &[],
        &[
            ("--by", true),
            ("--because", true),
            ("--expires", true),
            ("--from", true),
        ],
    ),
    v("rebind", &[], &[("--because", true)]),
    v(
        "test",
        &[],
        &[
            ("--level", true),
            ("--backend", true),
            ("--seed", true),
            ("--runs", true),
            ("--keep-going", false),
            ("--readonly", false),
            ("--licensed", false),
            ("--as-of", true),
            ("--replay", true),
            ("--accept", true),
            ("--mutate", true),
        ],
    ),
    v(
        "identify",
        &[],
        &[
            ("--from", true),
            ("--params", true),
            ("--capability", true),
            ("--estimator", true),
        ],
    ),
    v("cosim", &[], &[("--seed", true)]),
    v("coverage", &[], &[]),
    v(
        "bench",
        &["plan", "sheet", "run", "import", "dispose"],
        &[
            ("--fw", true),
            ("--assy", true),
            ("--rig", true),
            ("--eol", false),
            ("--pdf", false),
            ("--txt", false),
            ("--csv", false),
            ("--serial", true),
            ("--by", true),
            ("--lot", true),
            ("--fitted", true),
            ("--nonconformance", true),
            ("--condition", true),
            ("--as", true),
            ("--as-found", true),
            ("--because", true),
            ("--resume", false),
            ("--submit", false),
            ("--retest", true),
            ("--instrument", true),
            ("--scrap", true),
        ],
    ),
    v("impact", &[], &[("--working", false), ("--since", true)]),
    v("adapter", &["pin"], &[("--out", true)]),
    v("gc", &[], &[("--dry-run", false)]),
    v("reproduce", &[], &[("--readonly", false)]),
    v("vary", &[], &[]),
    v("build", &[], &[]),
];

/// Sub-verbs that are optional words, not required ones (`view inspect`).
const OPTIONAL_SUBS: &[(&str, &str)] = &[("view", "inspect")];

fn code(s: &str) -> Code {
    s.parse()
        .unwrap_or_else(|e| unreachable!("{s} is a code literal: {e:?}"))
}

/// `M00104 argument_unresolved`, `span: null`, the fix-it naming what to write instead.
#[must_use]
pub fn unresolved(what: String, fix: String) -> Vec<Diagnostic> {
    vec![Diagnostic::new(code("M00104")).note(what).fixit(FixIt {
        text: fix,
        replace: None,
    })]
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != cb);
            cur.push(sub.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn quoted(names: &[&str]) -> String {
    names
        .iter()
        .map(|n| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A word that is no name of `names`: the nearest names, or every name when none is near.
fn unknown(kind: &str, word: &str, owner: &str, names: &[&str]) -> Vec<Diagnostic> {
    let best = names.iter().map(|c| distance(word, c)).min().unwrap_or(0);
    let limit = 2.max(word.chars().count() / 3);
    let near: Vec<&str> = names
        .iter()
        .copied()
        .filter(|c| distance(word, c) == best)
        .collect();
    let fix = if best <= limit && !near.is_empty() {
        format!("did you mean {}", quoted(&near))
    } else if names.is_empty() {
        format!("`{owner}` takes no {kind}")
    } else {
        format!("the {kind}s are {}", quoted(names))
    };
    unresolved(format!("`{word}` is no {kind} of `{owner}`"), fix)
}

fn no_value(flag: &str) -> Vec<Diagnostic> {
    unresolved(
        format!("`{flag}` has no value"),
        format!("write `{flag} <value>`"),
    )
}

/// The global flags and their value rules, shared by every verb.
struct Globals {
    format: Option<Format>,
    workspace: Option<String>,
    version: bool,
}

fn take_value(
    it: &mut std::iter::Peekable<std::slice::Iter<'_, String>>,
    flag: &str,
) -> Result<String, Vec<Diagnostic>> {
    match it.next() {
        Some(v) if !v.starts_with("--") => Ok(v.clone()),
        _ => Err(no_value(flag)),
    }
}

/// Parses `argv` (without the binary name).
///
/// # Errors
/// `M00104 argument_unresolved` diagnostics for an argument outside the grammar.
#[allow(clippy::too_many_lines)] // one flat scan of the grammar
pub fn parse_args(argv: &[String]) -> Result<Args, Vec<Diagnostic>> {
    let mut g = Globals {
        format: None,
        workspace: None,
        version: false,
    };
    let mut verb: Option<&'static VerbSpec> = None;
    let mut sub: Option<String> = None;
    let mut flags: Vec<(String, Option<String>)> = Vec::new();
    let mut positionals: Vec<String> = Vec::new();
    let mut it = argv.iter().peekable();
    while let Some(a) = it.next() {
        if let Some((flag, val)) = a.split_once('=')
            && flag.starts_with("--")
        {
            return Err(unresolved(
                format!("`{a}` is no flag of `lithos`"),
                format!("write `{flag} {val}`"),
            ));
        }
        match a.as_str() {
            "--format" => {
                if g.format.is_some() {
                    return Err(unresolved(
                        "`--format` written twice".to_owned(),
                        "write `--format` once".to_owned(),
                    ));
                }
                g.format = Some(match take_value(&mut it, "--format")?.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    other => {
                        return Err(unresolved(
                            format!("`{other}` is no `--format` of `lithos`"),
                            "the formats are `text`, `json`".to_owned(),
                        ));
                    }
                });
            }
            "--workspace" => {
                if g.workspace.is_some() {
                    return Err(unresolved(
                        "`--workspace` written twice".to_owned(),
                        "write `--workspace` once".to_owned(),
                    ));
                }
                g.workspace = Some(take_value(&mut it, "--workspace")?);
            }
            "--version" => g.version = true,
            #[cfg(debug_assertions)]
            "--inject-defect" => {
                let name = take_value(&mut it, "--inject-defect")?;
                flags.push((a.clone(), Some(name)));
            }
            w if w.starts_with('-') && w.len() > 1 => {
                let Some(spec) = verb else {
                    let names: Vec<&str> = ["--format", "--workspace", "--version"].to_vec();
                    return Err(unknown("flag", w, "lithos", &names));
                };
                match spec.flags.iter().find(|(n, _)| *n == w) {
                    Some((_, true)) => {
                        let val = take_value(&mut it, w)?;
                        flags.push((w.to_owned(), Some(val)));
                    }
                    Some((_, false)) => flags.push((w.to_owned(), None)),
                    None => {
                        let mut names: Vec<&str> = spec.flags.iter().map(|(n, _)| *n).collect();
                        names.extend(["--format", "--workspace"]);
                        return Err(unknown("flag", w, spec.name, &names));
                    }
                }
            }
            word => match verb {
                None => {
                    let Some(spec) = VERBS.iter().find(|s| s.name == word) else {
                        let names: Vec<&str> = VERBS.iter().map(|s| s.name).collect();
                        return Err(unknown("verb", word, "lithos", &names));
                    };
                    verb = Some(spec);
                }
                Some(spec) => {
                    let first_word = sub.is_none() && positionals.is_empty() && flags.is_empty();
                    let optional = OPTIONAL_SUBS.contains(&(spec.name, word));
                    if first_word && (!spec.subs.is_empty() || optional) {
                        if spec.subs.contains(&word) || optional {
                            sub = Some(word.to_owned());
                            continue;
                        }
                        return Err(unknown("subcommand", word, spec.name, spec.subs));
                    }
                    positionals.push(word.to_owned());
                }
            },
        }
    }
    let command = match (verb, g.version) {
        (None, true) if flags.is_empty() && g.format.is_none() && g.workspace.is_none() => {
            Command::Version
        }
        (None, true) => {
            return Err(unresolved(
                "`--version` takes no other argument".to_owned(),
                "write `lithos --version` alone".to_owned(),
            ));
        }
        (Some(_), true) => {
            return Err(unresolved(
                "`--version` is written with no verb".to_owned(),
                "write `lithos --version` alone".to_owned(),
            ));
        }
        (None, false) => {
            let names: Vec<&str> = VERBS.iter().map(|s| s.name).collect();
            return Err(unresolved(
                "no verb".to_owned(),
                format!("the verbs are {}", quoted(&names)),
            ));
        }
        (Some(spec), false) => {
            if !spec.subs.is_empty() && sub.is_none() {
                return Err(unresolved(
                    format!("`{}` needs a subcommand", spec.name),
                    format!("the subcommands are {}", quoted(spec.subs)),
                ));
            }
            Command::Verb {
                verb: spec.name.to_owned(),
                sub,
                flags,
                positionals,
            }
        }
    };
    Ok(Args {
        command,
        format: g.format.unwrap_or(Format::Text),
        workspace: g.workspace,
    })
}
