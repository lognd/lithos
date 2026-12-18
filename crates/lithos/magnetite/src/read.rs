//! The two readers of slice 3 (lithos 10.2; decisions N14-L332, N14-L419): a spanned TOML parse,
//! then the closed key sets of edition 0.1. Pure: bytes in, records or diagnostics out.
//!
//! Order of refusal (plan D2, no cascade): a parse failure alone; else every unknown key
//! (`M00104 argument_unresolved`, nearest names printed); else every missing required key
//! (`M00125 manifest_incomplete`, the line to add). A key missing from a written table spans the
//! table's header; a missing top-level key or table spans line 1 column 1 (10.1 Spans).

use std::ops::Range;

use regolith_diag::{Code, Diagnostic, FixIt, Span};
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::{
    BenchScope, Dependency, KeyEntry, Manifest, Package, ProductTable, Toolchain, WorkspacePolicy,
};

const ARGUMENT_UNRESOLVED: &str = "M00104";
const MANIFEST_INCOMPLETE: &str = "M00125";

const TOP_KEYS: &[&str] = &[
    "edition",
    "workspace",
    "toolchain",
    "dependencies",
    "quartzite",
    "galena",
    "cuprite",
    "hematite",
    "fluorite",
    "sim",
    "policy",
    "bench_scopes",
    "adapters",
];
const PRODUCTS: &[&str] = &["quartzite", "galena", "cuprite", "hematite", "fluorite"];
const WORKSPACE_KEYS: &[&str] = &[
    "members",
    "version",
    "stores",
    "ledger_store",
    "operators",
    "labs",
];
const TOOLCHAIN_KEYS: &[&str] = &["lithos", "build", "cc"];
const DEPENDENCY_KEYS: &[&str] = &["version", "path"];
const KEY_ENTRY_KEYS: &[&str] = &["key", "valid", "signs"];
const SIM_KEYS: &[&str] = &["backends"];
const POLICY_KEYS: &[&str] = &[
    "waivers",
    "dep_waivers",
    "retire_waivers",
    "min_serials",
    "retire_age_report",
    "admit_attested",
    "min_grade",
    "admit_contract",
    "eol_fail_serials",
    "returns_fail_serials",
    "reworked_closes",
];
const ADAPTER_KEYS: &[&str] = &[
    "tool",
    "version",
    "kind",
    "binary",
    "parser",
    "data",
    "request",
    "carry",
    "step",
    "fields",
    "ignore",
    "completion",
    "kinds",
    "fingerprint",
    "checker",
    "max_posture",
    "network",
    "env",
];
const PACKAGE_TOP_KEYS: &[&str] = &["package"];
const PACKAGE_KEYS: &[&str] = &["name", "version", "products", "files", "requires"];

type Entry<'a, 'i> = (
    &'a Spanned<std::borrow::Cow<'i, str>>,
    &'a Spanned<DeValue<'i>>,
);

/// The diagnostics of one read, split by kind so unknown keys win over missing ones.
struct Ctx<'s> {
    file: &'s str,
    text: &'s str,
    unknown: Vec<(usize, Diagnostic)>,
    missing: Vec<(usize, Diagnostic)>,
}

impl<'s> Ctx<'s> {
    fn new(file: &'s str, text: &'s str) -> Ctx<'s> {
        Ctx {
            file,
            text,
            unknown: Vec::new(),
            missing: Vec::new(),
        }
    }

    /// 1-based line and column of a byte offset; columns count characters.
    fn pos(&self, at: usize) -> (u32, u32) {
        let at = at.min(self.text.len());
        let before = &self.text[..at];
        let line = before.matches('\n').count() + 1;
        let start = before.rfind('\n').map_or(0, |i| i + 1);
        let col = before[start..].chars().count() + 1;
        (
            u32::try_from(line).unwrap_or(u32::MAX),
            u32::try_from(col).unwrap_or(u32::MAX),
        )
    }

    fn span(&self, r: &Range<usize>) -> Span {
        let (line, col) = self.pos(r.start);
        let (end_line, end_col) = self.pos(r.end.max(r.start));
        Span {
            file: self.file.to_owned(),
            line,
            col,
            end_line,
            end_col,
        }
    }

    /// Line 1 column 1: where a missing top-level key or table is reported.
    fn head(&self) -> Span {
        Span {
            file: self.file.to_owned(),
            line: 1,
            col: 1,
            end_line: 1,
            end_col: 1,
        }
    }

    /// `M00104 argument_unresolved` at the key, the nearest names of its table as the fix-it.
    fn unknown(&mut self, key: &Spanned<std::borrow::Cow<'_, str>>, table: &str, known: &[&str]) {
        let name = key.get_ref().as_ref();
        let near = nearest(name, known);
        let shown = if table.is_empty() {
            format!("`{name}`")
        } else {
            format!("`{table}.{name}`")
        };
        let text = if near.is_empty() {
            format!("delete {shown}; no key of edition 0.1 is near it")
        } else {
            let list: Vec<String> = near.iter().map(|n| format!("`{n}`")).collect();
            format!("{shown} is not a key here; nearest: {}", list.join(", "))
        };
        let d = Diagnostic::new(code(ARGUMENT_UNRESOLVED))
            .span(self.span(&key.span()))
            .fixit(FixIt {
                text,
                replace: None,
            });
        self.unknown.push((key.span().start, d));
    }

    /// `M00125 manifest_incomplete` naming `key` and the line to add, at `at` (a header) or 1:1.
    fn missing(&mut self, at: Option<Range<usize>>, key: &str, line: &str) {
        let (order, span) = match at {
            Some(r) => (r.start, self.span(&r)),
            None => (0, self.head()),
        };
        let d = Diagnostic::new(code(MANIFEST_INCOMPLETE))
            .arg("file", self.file)
            .arg("key", key)
            .arg("line", line)
            .span(span);
        self.missing.push((order, d));
    }

    /// A value of the wrong type. No M code is registered for it (reported as a spec hole); it is
    /// refused as `M00125 manifest_incomplete` at the value, naming the key and the form to write.
    fn wrong(&mut self, value: &Range<usize>, key: &str, line: &str) {
        let d = Diagnostic::new(code(MANIFEST_INCOMPLETE))
            .arg("file", self.file)
            .arg("key", key)
            .arg("line", line)
            .span(self.span(value));
        self.missing.push((value.start, d));
    }

    /// A value of the right type that the 10.2 grammar of its key refuses: refused as `wrong`
    /// is, with a note in plain words (decision N14-L430).
    fn bad(&mut self, value: &Range<usize>, key: &str, line: &str, note: String) {
        let d = Diagnostic::new(code(MANIFEST_INCOMPLETE))
            .arg("file", self.file)
            .arg("key", key)
            .arg("line", line)
            .span(self.span(value))
            .note(note);
        self.missing.push((value.start, d));
    }

    fn finish<T>(mut self, value: T) -> Result<T, Vec<Diagnostic>> {
        let pick = if self.unknown.is_empty() {
            &mut self.missing
        } else {
            &mut self.unknown
        };
        if pick.is_empty() {
            return Ok(value);
        }
        pick.sort_by_key(|(at, _)| *at);
        Err(std::mem::take(pick).into_iter().map(|(_, d)| d).collect())
    }
}

fn code(s: &str) -> Code {
    s.parse().expect("registered M code")
}

/// Edit distance, for the nearest names.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = if ca == *cb {
                prev
            } else {
                1 + prev.min(row[j]).min(cur)
            };
            prev = cur;
        }
    }
    row[b.len()]
}

/// The known names at the least distance, when that distance is at most half the name's length.
fn nearest<'k>(name: &str, known: &[&'k str]) -> Vec<&'k str> {
    let best = known
        .iter()
        .map(|k| distance(name, k))
        .min()
        .unwrap_or(usize::MAX);
    if best > name.chars().count().div_ceil(2).max(2) {
        return Vec::new();
    }
    known
        .iter()
        .copied()
        .filter(|k| distance(name, k) == best)
        .collect()
}

/// The entries of a table in file order (the map is ordered by key).
fn entries<'a, 'i>(t: &'a DeTable<'i>) -> Vec<Entry<'a, 'i>> {
    let mut v: Vec<Entry<'a, 'i>> = t.iter().collect();
    v.sort_by_key(|(k, _)| k.span().start);
    v
}

fn find<'a, 'i>(t: &'a DeTable<'i>, key: &str) -> Option<&'a Spanned<DeValue<'i>>> {
    t.iter()
        .find(|(k, _)| k.get_ref().as_ref() == key)
        .map(|(_, v)| v)
}

fn string(cx: &mut Ctx<'_>, v: &Spanned<DeValue<'_>>, key: &str, line: &str) -> Option<String> {
    if let Some(s) = v.get_ref().as_str() {
        Some(s.to_owned())
    } else {
        cx.wrong(&v.span(), key, line);
        None
    }
}

fn strings(
    cx: &mut Ctx<'_>,
    v: &Spanned<DeValue<'_>>,
    key: &str,
    line: &str,
) -> Option<Vec<String>> {
    let all = v.get_ref().as_array().and_then(|a| {
        a.iter()
            .map(|x| x.get_ref().as_str().map(str::to_owned))
            .collect()
    });
    if all.is_none() {
        cx.wrong(&v.span(), key, line);
    }
    all
}

fn table<'a, 'i>(
    cx: &mut Ctx<'_>,
    v: &'a Spanned<DeValue<'i>>,
    key: &str,
    line: &str,
) -> Option<&'a DeTable<'i>> {
    let t = v.get_ref().as_table();
    if t.is_none() {
        cx.wrong(&v.span(), key, line);
    }
    t
}

/// Parses the bytes; a failure is the only diagnostic of the read.
fn parse<'s>(
    file: &str,
    bytes: &'s [u8],
) -> Result<(&'s str, Spanned<DeTable<'s>>), Vec<Diagnostic>> {
    let Ok(text) = std::str::from_utf8(bytes) else {
        let cx = Ctx::new(file, "");
        let d = Diagnostic::new(code(MANIFEST_INCOMPLETE))
            .arg("file", file)
            .arg("key", "ASCII text (the file is not UTF-8)")
            .arg("line", "a TOML 1.0 manifest in ASCII")
            .span(cx.head());
        return Err(vec![d]);
    };
    DeTable::parse(text).map(|t| (text, t)).map_err(|e| {
        let cx = Ctx::new(file, text);
        let span = e.span().map_or_else(|| cx.head(), |r| cx.span(&r));
        let msg = e.message().replace('\n', " ");
        vec![
            Diagnostic::new(code(MANIFEST_INCOMPLETE))
                .arg("file", file)
                .arg("key", format!("valid TOML 1.0 here ({})", msg.trim()))
                .arg("line", "the line in TOML 1.0 form")
                .span(span),
        ]
    })
}

/// Pushes every key of `t` outside `known` as unknown, and every key in `unread` to `out`.
fn closed(cx: &mut Ctx<'_>, t: &DeTable<'_>, table: &str, known: &[&str]) {
    for (k, _) in entries(t) {
        if !known.contains(&k.get_ref().as_ref()) {
            cx.unknown(k, table, known);
        }
    }
}

fn dotted(table: &str, key: &str) -> String {
    if table.is_empty() {
        key.to_owned()
    } else {
        format!("{table}.{key}")
    }
}

type Unread = Vec<(usize, String, Span)>;

/// A required string key of a table: its value, or a missing diagnostic at `at` (`None`: 1:1).
fn required(
    cx: &mut Ctx<'_>,
    t: &DeTable<'_>,
    at: Option<Range<usize>>,
    key: &str,
    line: &str,
) -> String {
    if let Some(v) = find(t, key) {
        string(cx, v, key, line).unwrap_or_default()
    } else {
        cx.missing(at, key, line);
        String::new()
    }
}

/// `[workspace]`: `members` and the optional `version`.
fn workspace(cx: &mut Ctx<'_>, root: &DeTable<'_>, unread: &mut Unread) -> Workspace {
    let Some(v) = find(root, "workspace") else {
        cx.missing(None, "[workspace]", "[workspace] with members = []");
        return Workspace::default();
    };
    let Some(t) = table(cx, v, "[workspace]", "[workspace]") else {
        return Workspace::default();
    };
    closed(cx, t, "workspace", WORKSPACE_KEYS);
    for (k, _) in entries(t) {
        let n = k.get_ref().as_ref();
        if n == "stores" || n == "ledger_store" {
            unread.push((k.span().start, dotted("workspace", n), cx.span(&k.span())));
        }
    }
    let version = find(t, "version").and_then(|x| string(cx, x, "version", "version = \"0.1.0\""));
    let members = if let Some(m) = find(t, "members") {
        let all = strings(cx, m, "members", "members = []").unwrap_or_default();
        check_members(cx, m);
        all
    } else {
        cx.missing(Some(v.span()), "members", "members = []");
        Vec::new()
    };
    Workspace {
        members,
        version,
        operators: keys(cx, t, "operators"),
        labs: keys(cx, t, "labs"),
    }
}

#[derive(Default)]
struct Workspace {
    members: Vec<String>,
    version: Option<String>,
    operators: Vec<KeyEntry>,
    labs: Vec<KeyEntry>,
}

const KEY_LINE: &str = "\"<name>\" = { key = \"ed25519:<base64 public key>\" }";

/// `operators` or `labs`: each entry a bare key string or a table (10.2 `[workspace]`).
fn keys(cx: &mut Ctx<'_>, workspace: &DeTable<'_>, which: &str) -> Vec<KeyEntry> {
    let mut out = Vec::new();
    let Some(v) = find(workspace, which) else {
        return out;
    };
    let Some(t) = table(cx, v, which, KEY_LINE) else {
        return out;
    };
    for (k, e) in entries(t) {
        let name = k.get_ref().to_string();
        let mut entry = KeyEntry {
            name: name.clone(),
            key: String::new(),
            valid: None,
            signs: None,
        };
        let (key, at) = if let Some(s) = e.get_ref().as_str() {
            (s.to_owned(), e.span())
        } else {
            let Some(et) = table(cx, e, &name, KEY_LINE) else {
                continue;
            };
            closed(cx, et, &format!("{which}.{name}"), KEY_ENTRY_KEYS);
            if let Some(x) = find(et, "valid") {
                entry.valid = window(cx, x);
            }
            if let Some(x) = find(et, "signs") {
                entry.signs = strings(cx, x, "signs", "signs = [\"<carry kind>\"]");
            }
            let Some(x) = find(et, "key") else {
                cx.missing(Some(k.span()), "key", KEY_LINE);
                continue;
            };
            let Some(s) = string(cx, x, "key", KEY_LINE) else {
                continue;
            };
            (s, x.span())
        };
        if key.strip_prefix("ed25519:").is_none_or(str::is_empty) {
            cx.bad(
                &at,
                &name,
                KEY_LINE,
                "a public key is written `ed25519:<base64>` (lithos 10.2)".to_owned(),
            );
        }
        entry.key = key;
        out.push(entry);
    }
    out
}

/// `valid = "<from>..=<to>"`, two dates with `from` not after `to`.
fn window(cx: &mut Ctx<'_>, v: &Spanned<DeValue<'_>>) -> Option<(String, String)> {
    let line = "valid = \"<yyyy-mm-dd>..=<yyyy-mm-dd>\"";
    let s = string(cx, v, "valid", line)?;
    let date = |d: &str| {
        d.len() == 10
            && d.bytes().enumerate().all(|(i, c)| match i {
                4 | 7 => c == b'-',
                _ => c.is_ascii_digit(),
            })
            && (1..=12).contains(&d[5..7].parse::<u32>().unwrap_or(0))
            && (1..=31).contains(&d[8..10].parse::<u32>().unwrap_or(0))
    };
    match s.split_once("..=") {
        Some((a, b)) if date(a) && date(b) && a <= b => Some((a.to_owned(), b.to_owned())),
        _ => {
            cx.bad(
                &v.span(),
                "valid",
                line,
                format!("`{s}` is not a window of two dates, first to last"),
            );
            None
        }
    }
}

/// Each `members` entry is a relative path to a directory under the root, listed once, not a
/// glob; `.` is the root itself and stands alone (10.2; decisions N14-L430, N14-L433).
fn check_members(cx: &mut Ctx<'_>, v: &Spanned<DeValue<'_>>) {
    let Some(a) = v.get_ref().as_array() else {
        return;
    };
    let line = "members = [\"<directory under the workspace root>\"]";
    let mut seen: Vec<String> = Vec::new();
    for x in a {
        let Some(m) = x.get_ref().as_str() else {
            continue;
        };
        if m.contains(['*', '?', '[', '{']) {
            cx.bad(
                &x.span(),
                "a plain directory",
                line,
                format!(
                    "`{m}` is a glob, and `members` has none: list each directory (lithos 10.2)"
                ),
            );
            continue;
        }
        let p = m.replace('\\', "/");
        let parts: Vec<&str> = p
            .split('/')
            .filter(|c| !c.is_empty() && *c != ".")
            .collect();
        if p.is_empty() || p.starts_with('/') || p.contains(':') || parts.contains(&"..") {
            cx.bad(
                &x.span(),
                "members",
                line,
                format!(
                    "`{m}` is not a directory inside the workspace root; a member is a relative path under it, without `..`"
                ),
            );
            continue;
        }
        if parts.is_empty() && a.len() > 1 {
            cx.bad(
                &x.span(),
                "a member list the root is alone in",
                "members = [\".\"] or a list of subdirectories",
                format!(
                    "`{m}` is the root itself and takes every source under it, so it is accepted only as the only entry"
                ),
            );
            continue;
        }
        let norm = parts.join("/");
        if seen.contains(&norm) {
            cx.bad(
                &x.span(),
                "members",
                line,
                format!("`{m}` is listed twice; delete this entry"),
            );
            continue;
        }
        seen.push(norm);
    }
}

/// Whether `name` is a package name of 10.2: dotted lower snake segments (`lib.ti`, `firmware`).
pub(crate) fn is_package_name(name: &str) -> bool {
    name.split('.').all(|seg| {
        let mut c = seg.chars();
        c.next().is_some_and(|f| f.is_ascii_lowercase())
            && c.all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '_')
    })
}

fn toolchain(cx: &mut Ctx<'_>, root: &DeTable<'_>, unread: &mut Unread) -> Toolchain {
    let mut out = Toolchain {
        lithos: String::new(),
        build: Vec::new(),
    };
    let Some(v) = find(root, "toolchain") else {
        cx.missing(None, "[toolchain]", "[toolchain] with lithos = \"0.1.0\"");
        return out;
    };
    let Some(t) = table(cx, v, "[toolchain]", "[toolchain]") else {
        return out;
    };
    closed(cx, t, "toolchain", TOOLCHAIN_KEYS);
    out.lithos = required(cx, t, Some(v.span()), "lithos", "lithos = \"0.1.0\"");
    let build_line = "build = { \"x86_64-linux\" = \"sha256:<install manifest hash>\" }";
    if let Some(b) = find(t, "build") {
        if let Some(bt) = table(cx, b, "build", build_line) {
            for (k, h) in entries(bt) {
                if let Some(h) = string(cx, h, "build", build_line) {
                    out.build.push((k.get_ref().to_string(), h));
                }
            }
        }
    } else {
        cx.missing(Some(v.span()), "build", build_line);
    }
    if let Some((k, _)) = t.iter().find(|(k, _)| k.get_ref().as_ref() == "cc") {
        unread.push((
            k.span().start,
            "toolchain.cc".to_owned(),
            cx.span(&k.span()),
        ));
    }
    out
}

fn dependencies(cx: &mut Ctx<'_>, root: &DeTable<'_>) -> Vec<Dependency> {
    let mut out = Vec::new();
    let Some(v) = find(root, "dependencies") else {
        return out;
    };
    let dep_line = "\"<name>\" = { version = \"<version>\", path = \"<relative path>\" }";
    let Some(t) = table(cx, v, "[dependencies]", "[dependencies]") else {
        return out;
    };
    for (k, d) in entries(t) {
        let name = k.get_ref().to_string();
        let span = cx.span(&k.span());
        if let Some(s) = d.get_ref().as_str() {
            out.push(Dependency {
                name,
                version: s.to_owned(),
                path: None,
                span,
            });
            continue;
        }
        let Some(dt) = table(cx, d, &name, dep_line) else {
            continue;
        };
        closed(cx, dt, &format!("dependencies.{name}"), DEPENDENCY_KEYS);
        let version = required(cx, dt, Some(k.span()), "version", "version = \"<version>\"");
        let path =
            find(dt, "path").and_then(|x| string(cx, x, "path", "path = \"<relative path>\""));
        out.push(Dependency {
            name,
            version,
            path,
            span,
        });
    }
    out
}

/// The product tables, `[sim]` and `[policy]`; the `[adapters.<id>]` keys as unread.
fn tables(
    cx: &mut Ctx<'_>,
    root: &DeTable<'_>,
    unread: &mut Unread,
) -> (Vec<ProductTable>, Vec<String>, WorkspacePolicy) {
    let mut products = Vec::new();
    let mut backends = vec!["host".to_owned()];
    let mut policy = WorkspacePolicy::default();
    for (k, v) in entries(root) {
        let n = k.get_ref().as_ref();
        let header = format!("[{n}]");
        if PRODUCTS.contains(&n) {
            let Some(t) = table(cx, v, &header, &header) else {
                continue;
            };
            for (pk, _) in entries(t) {
                let pn = pk.get_ref().as_ref();
                if pn != "version" {
                    unread.push((pk.span().start, dotted(n, pn), cx.span(&pk.span())));
                }
            }
            let version = find(t, "version").and_then(|x| {
                string(cx, x, "version", "version = \"0\"").map(|s| (s, cx.span(&x.span())))
            });
            products.push(ProductTable {
                product: n.to_owned(),
                version,
                span: cx.span(&v.span()),
            });
        } else if n == "sim" {
            if let Some(t) = table(cx, v, &header, &header) {
                closed(cx, t, n, SIM_KEYS);
                if let Some(x) = find(t, "backends") {
                    backends = sim_backends(cx, x);
                }
            }
        } else if n == "policy" {
            if let Some(t) = table(cx, v, &header, &header) {
                closed(cx, t, n, POLICY_KEYS);
                policy = workspace_policy(cx, t);
            }
        } else if n == "bench_scopes" {
            // read by `bench_scopes`; named here so the table is not an adapter
        } else if n == "adapters" {
            let Some(t) = table(cx, v, "[adapters.<id>]", "[adapters.<id>]") else {
                continue;
            };
            for (id, a) in entries(t) {
                let ids = id.get_ref().to_string();
                let header = format!("[adapters.{ids}]");
                let Some(at) = table(cx, a, &header, &header) else {
                    continue;
                };
                closed(cx, at, &format!("adapters.{ids}"), ADAPTER_KEYS);
                unread.push((
                    id.span().start,
                    format!("adapters.{ids}"),
                    cx.span(&id.span()),
                ));
            }
        }
    }
    (products, backends, policy)
}

/// `[bench_scopes]`: `name = "article"` or `name = "rig"` (lithos 10.2, decision N14-L503). Any
/// other value is refused, never read as an article.
fn bench_scopes(cx: &mut Ctx<'_>, root: &DeTable<'_>) -> Vec<(String, BenchScope)> {
    let mut out = Vec::new();
    let Some(v) = find(root, "bench_scopes") else {
        return out;
    };
    let Some(t) = table(cx, v, "[bench_scopes]", "[bench_scopes]") else {
        return out;
    };
    for (k, x) in entries(t) {
        let name = k.get_ref().to_string();
        let line = format!("{name} = \"article\"");
        let Some(s) = string(cx, x, &name, &line) else {
            continue;
        };
        match s.as_str() {
            "article" => out.push((name, BenchScope::Article)),
            "rig" => out.push((name, BenchScope::Rig)),
            _ => cx.bad(
                &x.span(),
                &name,
                &line,
                format!("`{s}` is not a bench scope: write `\"article\"` or `\"rig\"`"),
            ),
        }
    }
    out
}

fn sim_backends(cx: &mut Ctx<'_>, v: &Spanned<DeValue<'_>>) -> Vec<String> {
    let line = "backends = [\"host\"]";
    let all = strings(cx, v, "backends", line).unwrap_or_default();
    for x in v
        .get_ref()
        .as_array()
        .map(|a| a.iter())
        .into_iter()
        .flatten()
    {
        if let Some(s) = x.get_ref().as_str()
            && s.starts_with("target(")
        {
            cx.bad(
                &x.span(),
                "backends",
                line,
                format!("`{s}`: a `target(..)` backend is never listed here (lithos 10.3)"),
            );
        }
    }
    all
}

/// The keys of `[policy]` over their defaults.
fn workspace_policy(cx: &mut Ctx<'_>, t: &DeTable<'_>) -> WorkspacePolicy {
    let mut p = WorkspacePolicy::default();
    for (k, v) in entries(t) {
        let n = k.get_ref().as_ref();
        match n {
            "waivers" => count(cx, v, n, &mut p.waivers),
            "dep_waivers" => count(cx, v, n, &mut p.dep_waivers),
            "retire_waivers" => count(cx, v, n, &mut p.retire_waivers),
            "min_serials" => count(cx, v, n, &mut p.min_serials),
            "eol_fail_serials" => count(cx, v, n, &mut p.eol_fail_serials),
            "returns_fail_serials" => count(cx, v, n, &mut p.returns_fail_serials),
            "retire_age_report" => {
                let line = "retire_age_report = \"90d\"";
                if let Some(s) = string(cx, v, n, line) {
                    match s.strip_suffix('d').and_then(|d| d.parse().ok()) {
                        Some(d) => p.retire_age_report_days = d,
                        None => cx.bad(
                            &v.span(),
                            n,
                            line,
                            format!("`{s}` is not a number of days, as `90d`"),
                        ),
                    }
                }
            }
            "admit_attested" => {
                p.admit_attested =
                    strings(cx, v, n, "admit_attested = [\"<tool>\"]").unwrap_or_default();
            }
            "admit_contract" => {
                p.admit_contract =
                    strings(cx, v, n, "admit_contract = [\"<board>\"]").unwrap_or_default();
            }
            "min_grade" => {
                if let Some(s) = string(cx, v, n, "min_grade = \"assumed\"") {
                    p.min_grade = s;
                }
            }
            "reworked_closes" => match v.get_ref().as_bool() {
                Some(b) => p.reworked_closes = b,
                None => cx.wrong(&v.span(), n, "reworked_closes = false"),
            },
            _ => {}
        }
    }
    p
}

/// A non-negative integer key.
fn count(cx: &mut Ctx<'_>, v: &Spanned<DeValue<'_>>, key: &str, out: &mut u64) {
    let n = v
        .get_ref()
        .as_integer()
        .and_then(|i| u64::from_str_radix(i.as_str(), i.radix()).ok());
    match n {
        Some(n) => *out = n,
        None => cx.wrong(&v.span(), key, &format!("{key} = 0")),
    }
}

pub(crate) fn read_manifest(path: &str, bytes: &[u8]) -> Result<Manifest, Vec<Diagnostic>> {
    let (text, root) = parse(path, bytes)?;
    let mut cx = Ctx::new(path, text);
    let root = root.get_ref();
    let mut unread = Unread::new();
    closed(&mut cx, root, "", TOP_KEYS);
    let edition = required(&mut cx, root, None, "edition", "edition = \"0.1\"");
    let workspace = workspace(&mut cx, root, &mut unread);
    let toolchain = toolchain(&mut cx, root, &mut unread);
    let dependencies = dependencies(&mut cx, root);
    let (products, sim_backends, policy) = tables(&mut cx, root, &mut unread);
    let bench_scopes = bench_scopes(&mut cx, root);
    unread.sort_by_key(|(at, _, _)| *at);
    let m = Manifest {
        edition,
        members: workspace.members,
        version: workspace.version,
        toolchain,
        dependencies,
        products,
        operators: workspace.operators,
        labs: workspace.labs,
        sim_backends,
        policy,
        bench_scopes,
        unread: unread.into_iter().map(|(_, k, s)| (k, s)).collect(),
    };
    cx.finish(m)
}

pub(crate) fn read_package(path: &str, bytes: &[u8]) -> Result<Package, Vec<Diagnostic>> {
    let (text, root) = parse(path, bytes)?;
    let mut cx = Ctx::new(path, text);
    let root = root.get_ref();
    closed(&mut cx, root, "", PACKAGE_TOP_KEYS);
    let mut p = Package {
        name: String::new(),
        version: String::new(),
        products: Vec::new(),
        files: Vec::new(),
        unread: Vec::new(),
    };
    match find(root, "package") {
        None => cx.missing(
            None,
            "[package]",
            "[package] with name, version and products",
        ),
        Some(v) => {
            if let Some(t) = table(&mut cx, v, "[package]", "[package]") {
                closed(&mut cx, t, "package", PACKAGE_KEYS);
                let at = Some(v.span());
                p.name = required(&mut cx, t, at.clone(), "name", "name = \"<package name>\"");
                if let Some(v) = find(t, "name")
                    && v.get_ref().as_str().is_some()
                    && !is_package_name(&p.name)
                {
                    cx.bad(
                        &v.span(),
                        "name",
                        "name = \"<package name>\"",
                        format!(
                            "`{}` is not a package name: dotted lower snake segments, as `lib.ti` or `firmware` (10.2)",
                            p.name
                        ),
                    );
                }
                p.version = required(&mut cx, t, at.clone(), "version", "version = \"0.1.0\"");
                match find(t, "products") {
                    Some(x) => {
                        p.products = strings(&mut cx, x, "products", "products = [\"<product>\"]")
                            .unwrap_or_default();
                        for y in x
                            .get_ref()
                            .as_array()
                            .map(|a| a.iter())
                            .into_iter()
                            .flatten()
                        {
                            if let Some(w) = y.get_ref().as_str()
                                && !PRODUCTS.contains(&w)
                            {
                                let all: Vec<String> =
                                    PRODUCTS.iter().map(|q| format!("`{q}`")).collect();
                                cx.bad(
                                    &y.span(),
                                    "products",
                                    "products = [\"<product>\"]",
                                    format!(
                                        "`{w}` is no product; the products are {}",
                                        all.join(", ")
                                    ),
                                );
                            }
                        }
                    }
                    None => cx.missing(at, "products", "products = [\"<product>\"]"),
                }
                if let Some(x) = find(t, "files") {
                    p.files =
                        strings(&mut cx, x, "files", "files = [\"<glob>\"]").unwrap_or_default();
                }
                if let Some((k, _)) = t.iter().find(|(k, _)| k.get_ref().as_ref() == "requires") {
                    p.unread
                        .push(("package.requires".to_owned(), cx.span(&k.span())));
                }
            }
        }
    }
    cx.finish(p)
}
