//! What a run prints and writes (the slice 3 plan sections 3.4, 3.5; decisions
//! N14-L422, N14-L423, N14-L426, N14-L427). Pure: the binary prints the bytes and writes the
//! artifacts through `lithos-io`.

use quartzite_lir::print_unit;
use quartzite_obj::annotation_to_json;
use regolith_diag::{
    Diagnostic, ExitClass, Registry, Span, Symbol, exit_class, render_json, render_json_line,
    render_text,
};

use crate::cli::Format;
use crate::runner::TestTally;
use crate::source::Built;

/// Every class 3 cause of a run without a code (N14-L426): a form not built, printed as a plain
/// refusal (N14-L429), or a tool defect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Defect {
    /// A form this toolchain does not build, by name, at its place when it has one, with the
    /// plain words of the refusal (what is read there instead) when it has them (N14-L429).
    Unsupported {
        /// The form.
        form: String,
        /// Its place.
        at: Option<Span>,
        /// The plain words, when the refusal has them.
        what: Option<String>,
    },
    /// A broken invariant, a caught panic among them.
    Internal(String),
}

/// The outcome of one run, before it is printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutcome {
    /// `check`, `build` or `version`.
    pub verb: &'static str,
    /// The variant or program selector, when one was named.
    pub selector: Option<String>,
    /// The diagnostics, in the order the stages raised them.
    pub diagnostics: Vec<Diagnostic>,
    /// The tool defect that stopped the run, if any.
    pub defect: Option<Defect>,
    /// The tool defects after the first, when one pass found several (`qz check`, R1).
    pub more_defects: Vec<Defect>,
    /// A file the host would not read or write: `(path, host text)`, class 2 (N14-L427).
    pub io: Option<(String, String)>,
    /// The files written: workspace-relative path, bytes, `sha256:<hex>`.
    pub written: Vec<(String, u64, String)>,
    /// The `runtime:` line of the build, when stage 3 passed.
    pub ledger_line: Option<String>,
    /// The checks not run (N14-L423); printed on stderr when an image is written.
    pub unchecked: Vec<&'static str>,
    /// The `unchecked claims:` line of a program that writes a claim (decision N14-L475).
    pub claims_line: Option<String>,
    /// The checks of the image self-check (N14-L522) a build passed.
    pub self_check: Option<u32>,
    /// The counts of a `qz test` run that read its tests (decision N14-L474).
    pub tests: Option<TestTally>,
    /// One stderr line per waived test of a `qz test` run.
    pub waivers: Vec<String>,
}

/// The bytes of a run and its exit class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// Diagnostics and the summary, in the form asked for.
    pub stdout: Vec<u8>,
    /// Logs: a tool defect, an io failure, the not-checked block.
    pub stderr: Vec<u8>,
    /// The highest class raised.
    pub exit: ExitClass,
}

/// The not-checked names the command line adds to an outcome's own (slice 3 plan 3.5; N14-L423,
/// N14-L425, N14-L418).
const CLI_UNCHECKED: [&str; 6] = [
    "toolchain_pin",
    "package_hash",
    "lock",
    "run_cache_fresh",
    "build_report",
    "image_bin",
];

/// The note line after a tool defect (lithos 10.1, Outcomes without a code).
const DEFECT_NOTE: &str =
    "  = note: a defect or a limit of this toolchain, not an error in the workspace";
/// The note line after a form not built (N14-L429).
const NOT_BUILT_NOTE: &str =
    "  = note: a limit of this toolchain build; the workspace may be valid as written";

/// Append formatted text and a newline to a text buffer. Appending to a `String` cannot fail,
/// so there is no result to drop (unlike `writeln!`, whose `fmt::Result` is vacuous here).
fn emit_line(buf: &mut String, args: std::fmt::Arguments<'_>) {
    emit(buf, args);
    buf.push('\n');
}

/// Append formatted text to a text buffer (infallible, as [`emit_line`]).
fn emit(buf: &mut String, args: std::fmt::Arguments<'_>) {
    buf.push_str(&args.to_string());
}

/// A JSON string literal.
fn json_str(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                emit(&mut o, format_args!("\\u{:04x}", u32::from(c)));
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// The line of N14-L426 (as N14-L429 amends it) and its note, without the binary name.
fn defect_text(d: &Defect) -> (String, &'static str) {
    match d {
        Defect::Unsupported { form, at, what } => {
            let place = at
                .as_ref()
                .map(|s| format!("{}:{}:{}: ", s.file, s.line, s.col))
                .unwrap_or_default();
            let words = what
                .as_deref()
                .filter(|w| !w.is_empty())
                .map(|w| format!(": {w}"))
                .unwrap_or_default();
            (
                format!("not built: {place}`{form}` is not built by this toolchain{words}"),
                NOT_BUILT_NOTE,
            )
        }
        Defect::Internal(text) => (format!("tool defect: {text}"), DEFECT_NOTE),
    }
}

/// The defect line of N14-L426 and its note, on stderr.
fn push_defect(stderr: &mut String, d: &Defect) {
    let (line, note) = defect_text(d);
    emit_line(stderr, format_args!("qz: {line}"));
    stderr.push_str(note);
    stderr.push('\n');
}

/// The io line of N14-L427, on stderr.
fn push_io(stderr: &mut String, path: &str, host: &str) {
    emit_line(stderr, format_args!("qz: io: {path}: {host}"));
}

/// The text-form summary line: the counts, then the exit code.
fn push_summary(stdout: &mut String, counts: &str, exit: i32) {
    emit_line(stdout, format_args!("{counts}; exit {exit}"));
}

/// The image self-check line and the not-checked block of N14-L423, on stderr.
fn push_release_block(stderr: &mut String, o: &RunOutcome) {
    if let Some(n) = o.self_check {
        emit_line(stderr, format_args!("image self-check: {n} checks"));
    }
    let names = o.release_input();
    emit_line(
        stderr,
        format_args!("not a release input: {} checks not run", names.len()),
    );
    for n in names {
        emit_line(stderr, format_args!("{n}"));
    }
}

impl RunOutcome {
    /// The checks a build did not run: its own, then the command line's, each once. Not empty for
    /// every build of this toolchain (the list printed as `not a release input`; N14-L423).
    pub(crate) fn release_input(&self) -> Vec<&'static str> {
        let mut names: Vec<&'static str> = Vec::new();
        for n in self.unchecked.iter().chain(&CLI_UNCHECKED) {
            if !names.contains(n) {
                names.push(n);
            }
        }
        names
    }
}

/// Prints an outcome: each diagnostic in the text or JSON form of lithos 10.1, one summary, the
/// defect line of N14-L426, the io line of N14-L427, the block of N14-L423.
///
/// A diagnostic whose code is not registered cannot print (CANON K13): it is a tool defect, and
/// the run's defect if it has none.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/report.rs::a_diagnostic_prints_code_slug_span_and_fix_and_never_a_bare_code
// frob:tests crates/quartzite/qz/tests/report.rs::the_json_stream_is_one_object_per_diagnostic_then_one_summary
// frob:tests crates/quartzite/qz/tests/report.rs::a_clean_run_prints_one_summary_with_zero_counts
// frob:tests crates/quartzite/qz/tests/report.rs::the_exit_is_the_highest_class_raised
// frob:tests crates/quartzite/qz/tests/report.rs::a_tool_defect_names_the_form_and_its_line_and_is_no_user_diagnostic
// frob:tests crates/quartzite/qz/tests/report.rs::a_written_image_always_prints_the_unchecked_list
pub fn render(o: &RunOutcome, f: Format, r: &Registry) -> Rendered {
    let mut p = print_diagnostics(o, f, r);
    let stderr = print_outcome(o, f, &mut p);
    Rendered {
        stdout: p.stdout.into_bytes(),
        stderr: stderr.into_bytes(),
        exit: p.exit,
    }
}

/// What the diagnostic pass leaves for the rest of the outcome.
struct Printed {
    stdout: String,
    defect: Option<Defect>,
    errors: u64,
    reports: u64,
    exit: ExitClass,
}

/// Prints each diagnostic and counts them; an unregistered code becomes the run's defect.
fn print_diagnostics(o: &RunOutcome, f: Format, r: &Registry) -> Printed {
    let mut stdout = String::new();
    let mut defect = o.defect.clone();
    let (mut errors, mut reports) = (0u64, 0u64);
    let mut exit = ExitClass::Success;
    for d in &o.diagnostics {
        let (Ok(v), Ok(text), Ok(line)) =
            (render_json(d, r), render_text(d, r), render_json_line(d, r))
        else {
            defect.get_or_insert_with(|| {
                Defect::Internal("a stage raised a code the registry does not hold".to_owned())
            });
            continue;
        };
        match v["severity"].as_str() {
            Some("error") => {
                errors += 1;
                exit = exit.max(exit_class(d.code()));
            }
            Some("report") => reports += 1,
            _ => continue,
        }
        match f {
            Format::Text => stdout.push_str(&text),
            Format::Json => {
                stdout.push_str(&line);
                stdout.push('\n');
            }
        }
    }
    Printed {
        stdout,
        defect,
        errors,
        reports,
        exit,
    }
}

/// Prints the defects, waivers, io line, summary and not-checked block; returns stderr.
fn print_outcome(o: &RunOutcome, f: Format, p: &mut Printed) -> String {
    let mut stderr = String::new();
    let (stdout, errors, reports) = (&mut p.stdout, p.errors, p.reports);
    let mut exit = p.exit;
    for d in p.defect.iter().chain(&o.more_defects) {
        exit = exit.max(ExitClass::ToolDefect);
        push_defect(&mut stderr, d);
    }
    for w in &o.waivers {
        stderr.push_str(w);
        stderr.push('\n');
    }
    if let Some((path, host)) = &o.io {
        exit = exit.max(ExitClass::Infrastructure);
        push_io(&mut stderr, path, host);
    }
    match f {
        Format::Text => {
            let sel = o
                .selector
                .as_deref()
                .map(|s| format!(" {s}"))
                .unwrap_or_default();
            // The lines after the `runtime:` line are what the claims solved (quartzite 5.1a
            // rule 1), printed as they are.
            for l in o.ledger_line.iter().flat_map(|l| l.lines().skip(1)) {
                stdout.push_str(l);
                stdout.push('\n');
            }
            if let Some(t) = &o.tests {
                stdout.push_str(&t.line());
                stdout.push('\n');
            }
            let tail = format!("{}{sel}: {errors} error, {reports} report", o.verb);
            push_summary(stdout, &tail, exit.code());
        }
        Format::Json => {
            let sel = o.selector.as_deref().map_or("null".to_owned(), json_str);
            let tests = o
                .tests
                .as_ref()
                .map(|t| format!(",\"tests\":{}", t.json()))
                .unwrap_or_default();
            let line = format!(
                "{{\"v\":1,\"summary\":true,\"verb\":{},\"selector\":{sel},\"counts\":{{\"error\":{errors},\"report\":{reports},\"proved\":0,\"graded\":0,\"unproved\":0,\"open_obligations\":0}}{tests},\"exit\":{}}}",
                json_str(o.verb),
                exit.code()
            );
            stdout.push_str(&line);
            stdout.push('\n');
        }
    }
    if let Some(l) = &o.claims_line {
        stderr.push_str(l);
        stderr.push('\n');
    }
    if !o.written.is_empty() {
        push_release_block(&mut stderr, o);
    }
    p.exit = exit;
    stderr
}
/// The artifacts of a build, workspace-relative path and bytes, under
/// `derived/quartzite/<program>/`: `<stem>.elf`, `<stem>.lir`, `<stem>.annotation.json` (N14-L422).
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/report.rs::the_artifacts_are_the_three_files_of_n14_l422
pub fn artifacts(b: &Built, program: &Symbol, stem: &str) -> Vec<(String, Vec<u8>)> {
    let dir = format!("derived/quartzite/{}/{stem}", program.as_str());
    let lir: Vec<u8> = b.units.iter().flat_map(print_unit).collect();
    vec![
        (format!("{dir}.elf"), b.linked.image.elf.clone()),
        (format!("{dir}.lir"), lir),
        (
            format!("{dir}.annotation.json"),
            annotation_to_json(&b.linked.annotation),
        ),
    ]
}
