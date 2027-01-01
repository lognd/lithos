//! `cup check [<board>] [--workspace <dir>] [--format text|json] [--deny-unchecked[=all|=own]]` and `cup --version`: the only module of `cup` that touches files.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use cuprite_board::{Compiled, compile_board};
use cuprite_front::{Failure, Source, read_board};
use regolith_diag::{Diagnostic, ExitClass, Registry, exit_class, render_json_line, render_text};

use crate::erc_report;

const MANIFEST: &str = "lithos.toml";
const SUFFIX: &str = ".board_netlist.lart";

/// What a run prints and how it exits.
pub(crate) struct Run {
    pub(crate) stdout: String,
    pub(crate) stderr: String,
    pub(crate) exit: ExitClass,
}

/// Why a run stopped.
enum Stop {
    Refused(Vec<Diagnostic>),
    /// A form this toolchain does not build (lithos 10.1, N14-L423): the whole stderr text.
    NotBuilt(String),
    Io(String),
}

impl From<Failure> for Stop {
    fn from(f: Failure) -> Stop {
        match f {
            Failure::User(d) => Stop::Refused(d),
            Failure::NotBuilt {
                what,
                path,
                line,
                col,
            } => Stop::NotBuilt(format!(
                "{path}:{line}:{col}: cup: not built: {what}; the netlist is formed from facet \
                 and generic parts, connectors, ports, std bridge instances, nets, rails, \
                 bonds, references, unused, boot, identity and power_mode"
            )),
        }
    }
}

fn diagnostic(code: &str) -> Diagnostic {
    Diagnostic::new(code.parse().expect("a registered code literal"))
}

fn argument(what: String) -> Stop {
    Stop::Refused(vec![diagnostic("M00104").note(what)])
}

fn io(rel: &str, e: impl std::fmt::Display) -> Stop {
    Stop::Io(format!("cup: io: {rel}: {e}"))
}

pub(crate) fn run(argv: &[String], cwd: &Path) -> Run {
    let mut out = Run {
        stdout: String::new(),
        stderr: String::new(),
        exit: ExitClass::Success,
    };
    let format = format_of(argv);
    let result = match arguments(argv) {
        // `cup --version` (lithos 10.1): the line alone, no summary, no workspace read.
        Ok(Parsed::Version) => {
            out.stdout = format!("cup {} build=none\n", env!("CARGO_PKG_VERSION"));
            return out;
        }
        Ok(Parsed::Check(asked)) => check(asked, cwd, &mut out),
        Err(stop) => Err(stop),
    };
    let errors = report(result, format, &mut out);
    summarize(format, errors, &mut out);
    out
}

/// Print each refusal or stop of `result`; how many refusals were printed.
fn report(result: Result<(), Stop>, format: Format, out: &mut Run) -> usize {
    let mut errors = 0_usize;
    match result {
        Ok(()) => {}
        Err(Stop::Refused(list)) => {
            for d in &grouped(&list, format) {
                errors += 1;
                print_refusal(d, format, out);
            }
        }
        Err(Stop::NotBuilt(line)) => report_not_built(&line, out),
        Err(Stop::Io(line)) => report_io(&line, out),
    }
    errors
}

/// The refusals as printed: in text, one finding for one line with the number of the other
/// instances that show it; in json, every record (cuprite 7.3).
fn grouped(list: &[Diagnostic], format: Format) -> Vec<Diagnostic> {
    if matches!(format, Format::Json) {
        return list.to_vec();
    }
    let mut seen: Vec<(usize, usize)> = Vec::new();
    for (i, d) in list.iter().enumerate() {
        let twin = d.at().and_then(|at| {
            seen.iter()
                .position(|&(f, _)| list[f].code() == d.code() && list[f].at() == Some(at))
        });
        match twin {
            Some(k) => seen[k].1 += 1,
            None => seen.push((i, 0)),
        }
    }
    seen.into_iter()
        .map(|(i, more)| match more {
            0 => list[i].clone(),
            1 => list[i].clone().note("and 1 more instance"),
            n => list[i].clone().note(format!("and {n} more instances")),
        })
        .collect()
}

/// One refusal on stdout in `format`, and its exit class folded into the run's.
fn print_refusal(d: &Diagnostic, format: Format, out: &mut Run) {
    out.exit = out.exit.max(exit_class(d.code()));
    let printed = match format {
        Format::Text => render_text(d, Registry::builtin()),
        Format::Json => render_json_line(d, Registry::builtin()).map(|l| l + "\n"),
    };
    if let Ok(t) = printed {
        out.stdout.push_str(&t);
    } else {
        out.exit = ExitClass::ToolDefect;
        out.stderr
            .push_str("cup: tool defect: an unregistered code\n");
    }
}

/// A form this toolchain does not build: a tool limit, not a fault in the workspace.
fn report_not_built(line: &str, out: &mut Run) {
    out.exit = ExitClass::ToolDefect;
    out.stderr.push_str(line);
    out.stderr.push_str(
        "\n  = note: a limit of this toolchain build; the workspace may be valid as written\n",
    );
}

/// A read or write the run could not complete.
fn report_io(line: &str, out: &mut Run) {
    out.exit = ExitClass::Infrastructure;
    out.stderr.push_str(line);
    out.stderr.push('\n');
}

/// The closing `check:` summary line.
fn summarize(format: Format, errors: usize, out: &mut Run) {
    match format {
        Format::Text => emit_line(
            &mut out.stdout,
            format_args!("check: {errors} error, 0 report; exit {}", out.exit.code()),
        ),
        Format::Json => emit_line(
            &mut out.stdout,
            format_args!(
                "{{\"v\":1,\"summary\":true,\"verb\":\"check\",\"selector\":null,\"counts\":{{\"error\":{errors},\
                 \"report\":0,\"proved\":0,\"graded\":0,\"unproved\":0,\"open_obligations\":0}},\"exit\":{}}}",
                out.exit.code()
            ),
        ),
    }
}

/// `--format` of lithos 10.1: `text` (default) or `json`, one object per line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Format {
    Text,
    Json,
}

/// The format a refusal prints in: `json` when `--format json` is written anywhere, so an
/// argument refusal after it is still a JSON stream (the `qz` rule).
fn format_of(argv: &[String]) -> Format {
    let json = argv
        .windows(2)
        .any(|w| w[0] == "--format" && w[1] == "json");
    if json { Format::Json } else { Format::Text }
}

/// What the command line asked for: the version line or a check.
enum Parsed<'a> {
    Version,
    Check(Asked<'a>),
}

/// What the command line asked for.
#[derive(Clone, Copy)]
struct Asked<'a> {
    board: Option<&'a str>,
    workspace: Option<&'a str>,
    /// `--deny-unchecked[=all|=own]` (N14-L502, N14-L922): an item reported unchecked is a
    /// refusal; `own` spares `join:` and `v0.5:` entries.
    deny_unchecked: Option<Deny>,
    /// `--format`: where the `<subject> -> <path>` log line goes (stdout in text, stderr in json).
    format: Format,
}

/// Which unchecked entries `--deny-unchecked` refuses (N14-L922).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Deny {
    /// Every entry; the bare flag is this.
    All,
    /// Every entry except `join:` and `v0.5:` entries.
    Own,
}

/// The value after a flag, or the refusal for a flag without its value (the `qz` rule).
fn flag_value<'a>(
    words: &mut std::slice::Iter<'a, String>,
    flag: &str,
    hint: &str,
) -> Result<&'a str, Stop> {
    match words.next() {
        // `--workspace` takes the next word whatever it is (`docs/using_cup.md`)
        Some(v) if flag == "--workspace" || !v.starts_with("--") => Ok(v.as_str()),
        _ => Err(argument(format!(
            "`{flag}` has no value; write `{flag} {hint}`"
        ))),
    }
}

/// The version request or the check asked for: the verb, the board name, the workspace
/// directory, `--format` and `--deny-unchecked`, from the command line (lithos 10.1). Flags
/// may stand anywhere; each is written once; `--version` stands alone.
#[allow(clippy::too_many_lines)]
fn arguments(argv: &[String]) -> Result<Parsed<'_>, Stop> {
    let mut words = argv.iter();
    let (mut verb, mut board, mut workspace): (Option<&str>, Option<&str>, Option<&str>) =
        (None, None, None);
    let (mut deny_unchecked, mut version, mut format): (Option<Deny>, bool, Option<Format>) =
        (None, false, None);
    while let Some(a) = words.next().map(String::as_str) {
        match a {
            "--deny-unchecked" | "--version" | "--format" | "--workspace" => {}
            _ if a.starts_with("--deny-unchecked=") => {}
            _ if a.starts_with("--") => {
                if let Some((flag, v)) = a.split_once('=')
                    && ["--format", "--workspace"].contains(&flag)
                {
                    return Err(argument(format!(
                        "`{a}` is not a form of `cup`; write `{flag} {v}`"
                    )));
                }
                return Err(argument(format!("unknown argument `{a}`")));
            }
            _ => {
                if a.starts_with('-') {
                    return Err(argument(format!("unknown argument `{a}`")));
                }
                match (verb, board) {
                    (None, _) => match a {
                        "check" => verb = Some(a),
                        "export" => {
                            return Err(Stop::NotBuilt(
                                "cup: not built: the verb `export`".to_owned(),
                            ));
                        }
                        other => {
                            return Err(argument(format!("`{other}` is not a verb of `cup`")));
                        }
                    },
                    (Some(_), None) => board = Some(a),
                    (Some(_), Some(_)) => {
                        return Err(argument(format!("unknown argument `{a}`")));
                    }
                }
                continue;
            }
        }
        let twice = match a {
            "--deny-unchecked" => deny_unchecked.replace(Deny::All).is_some(),
            _ if a.starts_with("--deny-unchecked=") => {
                let d = match &a["--deny-unchecked=".len()..] {
                    "all" => Deny::All,
                    "own" => Deny::Own,
                    w => {
                        return Err(argument(format!(
                            "`--deny-unchecked={w}`: the words are `all` and `own`"
                        )));
                    }
                };
                deny_unchecked.replace(d).is_some()
            }
            "--version" => std::mem::replace(&mut version, true),
            "--format" => {
                let seen = format.is_some();
                format = Some(match flag_value(&mut words, a, "text|json")? {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    "records" => {
                        return Err(Stop::NotBuilt(
                            "cup: not built: `--format records`".to_owned(),
                        ));
                    }
                    v => {
                        return Err(argument(format!(
                            "`{v}` is no `--format` value of `cup`; the values are `text` and `json`"
                        )));
                    }
                });
                seen
            }
            _ => {
                let seen = workspace.is_some();
                workspace = Some(flag_value(&mut words, a, "<dir>")?);
                seen
            }
        };
        if twice {
            return Err(argument(format!("`{a}` written twice; write `{a}` once")));
        }
    }
    if version {
        if verb.is_some() || deny_unchecked.is_some() || workspace.is_some() || format.is_some() {
            return Err(argument(
                "`--version` takes no verb and no other flag; write `cup --version` alone"
                    .to_owned(),
            ));
        }
        return Ok(Parsed::Version);
    }
    if verb.is_none() {
        return Err(argument("`cup` needs a verb: `check`".to_owned()));
    }
    Ok(Parsed::Check(Asked {
        board,
        workspace,
        deny_unchecked,
        format: format.unwrap_or(Format::Text),
    }))
}

fn read(root: &Path, rel: &str) -> Result<Vec<u8>, Stop> {
    std::fs::read(root.join(rel)).map_err(|e| io(rel, e))
}

fn utf8(rel: &str, bytes: Vec<u8>) -> Result<String, Stop> {
    String::from_utf8(bytes).map_err(|e| io(rel, e))
}

/// Append one line to a text buffer. Appending to a `String` cannot fail, so there is no
/// result to drop (unlike `writeln!`, whose `fmt::Result` is vacuous here).
fn emit_line(buf: &mut String, args: std::fmt::Arguments<'_>) {
    buf.push_str(&args.to_string());
    buf.push('\n');
}

fn manifest_missing() -> Stop {
    Stop::Refused(vec![
        diagnostic("M00125")
            .arg("file", MANIFEST)
            .arg("key", "[workspace]")
            .arg("line", "[workspace]"),
    ])
}

/// The nearest of `start` and its ancestors whose `lithos.toml` is a workspace manifest.
fn find_root(start: &Path) -> Result<PathBuf, Stop> {
    let start = std::path::absolute(start).unwrap_or_else(|_| start.to_path_buf());
    for dir in start.ancestors() {
        match std::fs::read(dir.join(MANIFEST)) {
            Ok(b) => {
                if String::from_utf8_lossy(&b)
                    .lines()
                    .any(|l| l.split('#').next().unwrap_or("").trim() == "[workspace]")
                {
                    return Ok(dir.to_path_buf());
                }
            }
            Err(e) => {
                // NotFound only means no manifest in this directory: keep walking to the root.
                if e.kind() != ErrorKind::NotFound {
                    return Err(io(MANIFEST, e));
                }
            }
        }
    }
    Err(manifest_missing())
}

/// The files under `root/rel` with extension `ext`, sorted; `derived/` and directories whose
/// name starts with `.` are passed over.
fn walk(root: &Path, rel: &str, ext: &str, out: &mut Vec<String>) -> Result<(), Stop> {
    let at = if rel.is_empty() { "." } else { rel };
    let mut names = Vec::new();
    for e in std::fs::read_dir(root.join(at)).map_err(|e| io(at, e))? {
        let e = e.map_err(|x| io(at, x))?;
        let ty = e.file_type().map_err(|x| io(at, x))?;
        names.push((e.file_name().to_string_lossy().into_owned(), ty.is_dir()));
    }
    names.sort();
    for (name, is_dir) in names {
        let child = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if !is_dir {
            if Path::new(&name).extension().is_some_and(|e| e == ext) {
                out.push(child);
            }
        } else if name != "derived" && !name.starts_with('.') {
            walk(root, &child, ext, out)?;
        }
    }
    Ok(())
}

/// The run-cache directory of a member's netlists.
fn run_dir(member: &str) -> String {
    if member.is_empty() {
        ".lithos/run/cuprite".to_owned()
    } else {
        format!(".lithos/run/{member}/cuprite")
    }
}

/// Remove the netlists an earlier run published for the selected boards, so that a refused
/// check leaves none behind.
fn forget(root: &Path, members: &[String], board: Option<&str>) -> Result<(), Stop> {
    for member in members {
        let dir = run_dir(member);
        let entries = match std::fs::read_dir(root.join(&dir)) {
            Ok(e) => e,
            Err(e) if e.kind() == ErrorKind::NotFound => continue,
            Err(e) => return Err(io(&dir, e)),
        };
        for e in entries {
            let e = e.map_err(|x| io(&dir, x))?;
            let name = e.file_name().to_string_lossy().into_owned();
            let selected = name.strip_suffix(SUFFIX).is_some_and(|stem| {
                board.is_none_or(|b| stem.split_once('@').is_some_and(|(n, _)| n == b))
            });
            if selected {
                std::fs::remove_file(e.path()).map_err(|x| io(&format!("{dir}/{name}"), x))?;
            }
        }
    }
    Ok(())
}

/// The layout comparison of one board (cuprite 7.20): the `.kicad_pcb` file its `layout:` line
/// names, read relative to the member directory. A refusal stops the run; what is not compared
/// is named in `notes`, never dropped.
fn compare_layout(
    root: &Path,
    member: &str,
    source: &str,
    c: &Compiled,
    notes: &mut String,
) -> Result<(), Stop> {
    let subject = c.carry.subject();
    let layout = match &c.layout {
        None => return Ok(()),
        Some(Ok(l)) => l,
        Some(Err(Failure::NotBuilt { what, .. })) => {
            emit_line(
                notes,
                format_args!("{subject}: layout not compared: {what}"),
            );
            return Ok(());
        }
        Some(Err(f)) => return Err(f.clone().into()),
    };
    let rel = if member.is_empty() {
        layout.file.clone()
    } else {
        format!("{member}/{}", layout.file)
    };
    let bytes = match std::fs::read(root.join(&rel)) {
        Ok(b) => b,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            emit_line(
                notes,
                format_args!(
                    "{subject}: layout not compared: `{rel}` (named in {source}) does not exist"
                ),
            );
            return Ok(());
        }
        Err(e) => return Err(io(&rel, e)),
    };
    let text = utf8(&rel, bytes)?;
    let outcome = cuprite_interchange::compare(layout, &text)?;
    for l in &outcome.listed {
        emit_line(notes, format_args!("{subject}: layout lists: {l}"));
    }
    emit_line(
        notes,
        format_args!(
            "{subject}: layout compared with `{rel}`; not compared: {}",
            outcome.not_compared.join(", ")
        ),
    );
    Ok(())
}

/// `R26344 waiver_ceiling_exceeded`: more counted waivers than `[policy] waivers` allows.
fn ceiling(count: usize, allowed: u64) -> Diagnostic {
    let s = if count == 1 { "" } else { "s" };
    diagnostic("R26344").note(format!(
        "{count} counted waiver{s} and the ceiling is `waivers: {allowed}`; raise `waivers` \
         under `[policy]` in lithos.toml or remove a waiver"
    ))
}

/// Refuse a board that counts more waivers than `[policy] waivers` allows.
fn over_ceiling(c: &Compiled, allowed: u64) -> Result<(), Stop> {
    if c.waivers as u64 > allowed {
        return Err(Stop::Refused(vec![ceiling(c.waivers, allowed)]));
    }
    Ok(())
}

fn check(asked: Asked<'_>, cwd: &Path, out: &mut Run) -> Result<(), Stop> {
    let Asked {
        board: wanted,
        workspace,
        deny_unchecked,
        format,
    } = asked;
    let start = workspace.map_or_else(|| cwd.to_path_buf(), |w| cwd.join(w));
    let root = find_root(&start)?;
    let manifest =
        magnetite::read_manifest(MANIFEST, &read(&root, MANIFEST)?).map_err(Stop::Refused)?;
    let members: Vec<String> = manifest
        .members
        .iter()
        .map(|m| if m == "." { String::new() } else { m.clone() })
        .collect();
    forget(&root, &members, wanted)?;

    let mut packages: Vec<(String, String, String)> = Vec::new();
    for dep in &manifest.dependencies {
        let Some(dir) = &dep.path else { continue };
        if !root.join(dir).is_dir() {
            let missing = diagnostic("M00125")
                .arg("file", MANIFEST)
                .arg("key", dep.name.as_str())
                .arg("line", "a `path` that names a directory");
            return Err(Stop::Refused(vec![missing]));
        }
        let mut files = Vec::new();
        walk(&root, dir, "cupp", &mut files)?;
        for f in files {
            let text = utf8(&f, read(&root, &f)?)?;
            packages.push((dep.name.clone(), f, text));
        }
    }
    let packages: Vec<(&str, Source<'_>)> = packages
        .iter()
        .map(|(name, path, text)| (name.as_str(), Source { path, text }))
        .collect();

    // Every selected board compiles before any netlist is written.
    let mut built: BTreeMap<String, Compiled> = BTreeMap::new();
    let mut notes = String::new();
    for member in &members {
        let mut files = Vec::new();
        walk(&root, member, "cup", &mut files)?;
        for f in files {
            let text = utf8(&f, read(&root, &f)?)?;
            let source = Source {
                path: &f,
                text: &text,
            };
            if wanted.is_some_and(|w| read_board(source).is_ok_and(|b| b.name != w)) {
                continue;
            }
            let c = compile_board(source, &packages)?;
            over_ceiling(&c, manifest.policy.waivers)?;
            compare_layout(&root, member, &f, &c, &mut notes)?;
            let rel = format!("{}/{}@{}{SUFFIX}", run_dir(member), c.board, c.rev);
            if built.insert(rel, c).is_some() {
                return Err(Stop::NotBuilt(format!(
                    "{f}:1:1: cup: not built: two boards of one name and revision"
                )));
            }
        }
    }
    if let Some(w) = wanted
        && built.is_empty()
    {
        return Err(argument(format!("no board is named `{w}`")));
    }

    let passed = run_gate(deny_unchecked, &built)?;

    out.stderr.push_str(&notes);
    out.stderr.push_str(&passed);
    let writer = lithos_io::Writer::new(&root);
    for (rel, c) in &built {
        writer
            .write_run_cache(Path::new(rel), &regolith_carry::print(&c.carry))
            .map_err(|e| match e {
                lithos_io::IoError::Host { text, .. } => io(rel, text),
                lithos_io::IoError::Refused { why, .. } => {
                    Stop::NotBuilt(format!("cup: tool defect: {rel}: {why}"))
                }
            })?;
        push_published(out, c, rel, format);
        push_not_checked(out, c);
        push_unplaced(out, c);
        push_erc_report(out, c);
        push_unchecked_claims(out, c);
        push_notes(out, c);
        let committed = rel
            .split_once("cuprite/")
            .map(|(_, f)| format!("derived/cuprite/{f}"));
        if let Some(path) = committed.filter(|p| root.join(p).exists()) {
            emit_line(
                &mut out.stderr,
                format_args!(
                    "note: the committed `{path}` is what a build reads, not the file just published"
                ),
            );
        }
    }
    Ok(())
}

/// The v0 rows of cuprite 7.5 with no running code, one `not checked` entry each (decision
/// N14-L505). A row leaves this list when its code runs and either proves or refuses; a row
/// that is only partly read (E10 reads the pull rise time of C51002 only, E13 the part
/// resolution only, E26 runs clauses 1 to 4 and not clause 5) stays on it. E1, E3, E4 and E12 run; E7, E9, E17, E18 and the bank half of E11
/// are v0.5 and E21 to E24 are no rows (7.5). The per-board set is this list plus the rows the
/// board leaves `unproved` (`erc_report`, N14-L507).
const ERC_NOT_RUN: [&str; 14] = [
    "erc:E2", "erc:E5", "erc:E6", "erc:E8", "erc:E10", "erc:E11", "erc:E13", "erc:E14", "erc:E15",
    "erc:E16", "erc:E19", "erc:E20", "erc:E25", "erc:E26",
];

/// The erc rows of `c` that run no code: `ERC_NOT_RUN`, without E11 on a board with an `fpga_if`
/// member, which names the join `join:E11_io_standard` for `lithos check` instead (decision
/// N14-L916).
fn not_run(c: &Compiled) -> Vec<&'static str> {
    let joined = c.skipped.iter().any(|s| s == "join:E11_io_standard");
    ERC_NOT_RUN
        .iter()
        .copied()
        .filter(|row| !(joined && *row == "erc:E11"))
        .collect()
}

/// The names a compiled board reports unchecked: each erc row no build runs or that the board
/// leaves `unproved`, and every skipped row, each once, sorted (the `not checked` line of
/// stderr). Computed per board (decision N14-L507).
fn unchecked_names(c: &Compiled) -> Vec<String> {
    let mut names = erc_report::report(&not_run(c), &c.erc).unchecked;
    names.extend(c.skipped.iter().cloned());
    names.sort_unstable();
    names.dedup();
    names
}

/// The gate of one compiled board under `--deny-unchecked` (N14-L502, N14-L922): `Ok` is the
/// own-gate pass line (empty under `all`, which cannot pass), `Err` is `M00129 unchecked_denied`.
/// The erc rows that have no code and the rows left `unproved` are among the names (N14-L505,
/// N14-L507), so a denied run refuses until the last v0 row runs and proves: nothing is
/// published. Under `own` the refusal names only the entries `own` does not spare.
fn gate(mode: Deny, c: &Compiled) -> Result<String, Box<Diagnostic>> {
    let names = unchecked_names(c);
    let refused = match mode {
        Deny::All => names,
        Deny::Own => match erc_report::own_gate(c.carry.subject(), &names) {
            Ok(line) => return Ok(format!("{line}\n")),
            Err(refused) => refused,
        },
    };
    if refused.is_empty() {
        return Ok(String::new());
    }
    Err(Box::new(
        diagnostic("M00129")
            .arg("subject", c.carry.subject())
            .arg("items", refused.join(", ")),
    ))
}

/// The gate over every built board: the own-gate pass lines for stderr, or every refusal.
fn run_gate(mode: Option<Deny>, built: &BTreeMap<String, Compiled>) -> Result<String, Stop> {
    let Some(mode) = mode else {
        return Ok(String::new());
    };
    let (mut passed, mut refusals) = (String::new(), Vec::new());
    for c in built.values() {
        match gate(mode, c) {
            Ok(line) => passed.push_str(&line),
            Err(d) => refusals.push(*d),
        }
    }
    if refusals.is_empty() {
        Ok(passed)
    } else {
        Err(Stop::Refused(refusals))
    }
}

/// One `<subject>: note: <text>` line per chain note of the compiled board (stderr).
fn push_notes(out: &mut Run, c: &Compiled) {
    for note in &c.notes {
        out.stderr.push_str(c.carry.subject());
        out.stderr.push_str(": note: ");
        out.stderr.push_str(note);
        out.stderr.push('\n');
    }
}

/// The `not checked` line of one compiled board (stderr): what the compiler did not run.
fn push_not_checked(out: &mut Run, c: &Compiled) {
    let line = format!(
        "{}: not checked: {}\n",
        c.carry.subject(),
        unchecked_names(c).join(", ")
    );
    out.stderr.push_str(&line);
}

/// One line for each module of the file that no board of it places (stderr): it has no flat
/// board, so only its names and wires were checked (cuprite 7.3, decision N14-M257).
fn push_unplaced(out: &mut Run, c: &Compiled) {
    for module in &c.unplaced {
        emit_line(
            &mut out.stderr,
            format_args!("{module}: placed by no board, only its names and wires were checked"),
        );
    }
}

/// The erc lines of one compiled board (stderr): the rows checked with no subject and the
/// missing fact of each `unproved` row (decision N14-L507).
fn push_erc_report(out: &mut Run, c: &Compiled) {
    let report = erc_report::report(&not_run(c), &c.erc);
    let subject = c.carry.subject();
    if !report.no_subject.is_empty() {
        let line = format!(
            "{subject}: checked: no subject: {}\n",
            report.no_subject.join(", ")
        );
        out.stderr.push_str(&line);
    }
    for why in &report.why {
        let line = format!("{subject}: unproved: {why}\n");
        out.stderr.push_str(&line);
    }
}

/// The fixed `unchecked claims` line of one compiled board (stderr): a count a reader cannot
/// take for a pass.
fn push_unchecked_claims(out: &mut Run, c: &Compiled) {
    let requires = c.skipped.iter().filter(|w| *w == "require").count();
    let erc_rows = erc_report::report(&not_run(c), &c.erc).unchecked.len();
    let line = format!(
        "{}: unchecked claims: {requires} require rows, {} other rows, and {} erc rows; none of them changes the exit code\n",
        c.carry.subject(),
        c.skipped.len() - requires,
        erc_rows
    );
    out.stderr.push_str(&line);
}

/// The `<subject> -> <path>` line of one published board: stdout in text; a log, so stderr, under
/// `--format json`, where every stdout line is an object (lithos 10.1).
fn push_published(out: &mut Run, c: &Compiled, rel: &str, format: Format) {
    let log = match format {
        Format::Text => &mut out.stdout,
        Format::Json => &mut out.stderr,
    };
    emit_line(log, format_args!("{} -> {rel}", c.carry.subject()));
}
