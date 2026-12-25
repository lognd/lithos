//! The seam from source (lithos 14.4 IC-QZ; decision N14-L412): stages 0 to 6, then `build_units`.
//!
//! Package WP-Q (ticket ~MSXBHS6). `build_program` orders `compile_facts`, the acceptance of the one
//! board carry, `bind_board`, `check_program`, `context_graph`, `lower`, `startup_unit`,
//! `region_table` and `build_units`; it opens no file. A construct outside the slice subset (more
//! than one carry, no program source, a `use` line without `as`) is a tool defect naming it,
//! located where it is in a source (N14-L417), never a silent accept (slice 2 plan section 4,
//! rule 1).

use std::collections::{BTreeMap, BTreeSet};

use quartzite_front::{
    Ceilings, Checked, FactDb, File, FrontDefect, FrontFailure, IdleMode, Init, PolicyValue,
    bind_board, check_program_under, compile_facts,
};
use quartzite_link::{Linked, Region, RegionTable};
use quartzite_lir::{ForeignSym, LirUnit, verify_all};
use quartzite_mc::McTable;
use quartzite_mid::{BootPlan, MidDefect, MidFailure, context_graph, lower, lower_all};
use quartzite_obj::{Backend, InstructionRow};
use quartzite_rt::{Idle, InitStep, StartupSpec, startup_unit};
use regolith_carry::{KindRegistry, PROFILE_V1};
use regolith_diag::{Code, Diagnostic, Severity, Span, Symbol};

use crate::{BuildFailure, build_units_checked};

/// What a build from source is given. Every file is bytes; `qz` opens none.
#[derive(Debug, Clone, Copy)]
pub struct ProgramInput<'a> {
    /// The member name.
    pub program: &'a Symbol,
    /// The `.qz` files of the member.
    pub sources: &'a [File<'a>],
    /// The `.lart` carries the program `use`s.
    pub carries: &'a [File<'a>],
    /// The `.qzp` and `.qzf` files of its packages.
    pub facts: &'a [File<'a>],
}

/// A build from source.
#[derive(Debug, Clone)]
pub struct Built {
    /// Every unit in unit order; `units[0]` is `startup`.
    pub units: Vec<LirUnit>,
    /// The foreign symbols.
    pub foreign: Vec<ForeignSym>,
    /// The region table the link read.
    pub regions: RegionTable,
    /// The link's output.
    pub linked: Linked,
    /// The `runtime:` line of the build report.
    pub ledger_line: String,
    /// Each claimed resource with an MMIO extent `[lo, hi)`, in ledger order.
    pub taken: Vec<(Symbol, u64, u64)>,
    /// The checks the build did not run; not empty means the image is not a release input.
    pub unchecked: Vec<&'static str>,
    /// The `unchecked claims:` line, when the program writes a claim (decision N14-L475).
    pub claims_line: Option<String>,
    /// The checks of the image self-check (AN8 to AN11) that ran and passed.
    pub self_check: u32,
    /// The facts AN8 to AN11 read, `None` for a profile they do not cover.
    pub image_facts: Option<quartzite_emit::ImageFacts>,
}

/// Why a build from source failed. Only `User`, and `Build(BuildFailure::Link(..))`, are the
/// user's; every other variant is a tool defect (exit class 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramFailure {
    /// Registered codes of stages 0 to 6.
    User(Vec<Diagnostic>),
    /// A defect of stages 0 to 2.
    Front(FrontDefect),
    /// A defect of stages 3 to 6.
    Mid(MidDefect),
    /// A failure of `build_units`.
    Build(BuildFailure),
}

impl From<FrontFailure> for ProgramFailure {
    fn from(f: FrontFailure) -> Self {
        match f {
            FrontFailure::User(ds) => Self::User(ds),
            FrontFailure::Defect(d) => Self::Front(d),
        }
    }
}

impl From<MidFailure> for ProgramFailure {
    fn from(f: MidFailure) -> Self {
        match f {
            MidFailure::User(ds) => Self::User(ds),
            MidFailure::Defect(d) => Self::Mid(d),
        }
    }
}

impl std::fmt::Display for ProgramFailure {
    /// The text a person reads: each user diagnostic in the text form of lithos 10.1, or the tool
    /// defect with its place and plain words (decision N14-L417).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::User(ds) => {
                for d in ds {
                    match regolith_diag::render_text(d, regolith_diag::Registry::builtin()) {
                        Ok(t) => f.write_str(&t)?,
                        Err(e) => writeln!(f, "{e}")?,
                    }
                }
                Ok(())
            }
            Self::Front(d) => writeln!(f, "{d}"),
            Self::Mid(d) => writeln!(f, "{d}"),
            Self::Build(b) => writeln!(f, "build failed: {b:?}"),
        }
    }
}

fn code(s: &str) -> Code {
    s.parse().expect("a registered code literal")
}

fn front_unsupported(what: impl Into<String>) -> ProgramFailure {
    ProgramFailure::Front(FrontDefect::Unsupported(what.into()))
}

/// `Q34401 runtime_entry_missing` for an entry the image itself needs (20.0: the baseline image
/// has a stack and a vector table).
fn entry_missing(entry: &str, span: Option<&Span>) -> ProgramFailure {
    let (n, name, what) = match entry {
        "stack" => (
            "S1",
            "ENTRY",
            "stack: board.<region>[<lo>..<hi>], one RAM range",
        ),
        "vectors" => (
            "S0",
            "RESET",
            "vectors: board.image.<slot>, the image slot of the vector table",
        ),
        "init" => (
            "S2",
            "CRT0",
            "init: [zero(.bss), copy(.data, from: <region>)], zeroed and initialised data",
        ),
        _ => (
            "S0",
            "RESET",
            "runtime { ..board.runtime }, the part's runtime record",
        ),
    };
    let d = Diagnostic::new(code("Q34401"))
        .arg("construct", "the image")
        .arg("context", "boot")
        .arg("entry", entry)
        .arg("n", n)
        .arg("name", format!("{name}, a startup step and not a service"))
        .arg("what it takes", what)
        .arg("resources", "the regions and slots of the part facet")
        .arg(
            "listed alternatives",
            "none: every image has a reset entry, a stack and a vector table",
        );
    ProgramFailure::User(vec![match span {
        Some(s) => d.span(s.clone()),
        None => d,
    }])
}

/// `Q88001 placement_no_region` naming the placement.
fn no_region(place: impl Into<String>) -> ProgramFailure {
    let place = place.into();
    ProgramFailure::User(vec![
        Diagnostic::new(code("Q88001"))
            .arg("place", place.clone())
            .note(format!(
                "`{place}`: the part facet states no region that holds it, or the range is empty or leaves its region"
            )),
    ])
}

/// [`no_region`] at the `runtime` block that names the placement (finding O4 of ~04Y1TJR).
fn no_region_at(span: &Span) -> impl Fn(String) -> ProgramFailure + '_ {
    move |place| match no_region(place) {
        ProgramFailure::User(ds) => {
            ProgramFailure::User(ds.into_iter().map(|d| d.span(span.clone())).collect())
        }
        other => other,
    }
}

/// The region table of a program: the part's regions, the default placement of each section kind
/// and the stack of `runtime { stack: }`.
///
/// Reading (29.5.7 Region table, 20.4): code, vectors and read-only data go to the region of the
/// image slot `runtime { vectors: }` names, bounded by the slot; `data`, `bss` and `noinit` go to
/// the region of `runtime { frames: }`, else to the stack's region; `data_load` is the `from:` of
/// the `copy(.data, ..)` step, else the code region. Every RAM region is offered whole; the stack
/// `<region>[lo..hi]` is fixed at its range by `stack_top` (N14-Q260), and the link places the run
/// kinds of that region below it, or above it when they do not fit below. Regions are listed in the
/// order they are first named here, never by spelling.
///
/// # Errors
/// [`ProgramFailure::User`]: `Q34401 runtime_entry_missing` with no `runtime`, no `stack:` or no
/// `vectors:`; `Q88001 placement_no_region` for a region or slot the facts do not state, or a stack
/// range that is empty or leaves its region.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_seam_from_source_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/source.rs::the_baseline_program_builds_to_a_verified_image
pub fn region_table(c: &Checked, facts: &FactDb) -> Result<RegionTable, ProgramFailure> {
    let Some(rt) = c.items.runtime.as_ref() else {
        return Err(entry_missing("runtime", None));
    };
    let no_region = no_region_at(&rt.span);
    let (stack_name, stack_lo, stack_hi) = rt
        .stack
        .clone()
        .ok_or_else(|| entry_missing("stack", Some(&rt.span)))?;
    let slot = rt
        .vectors
        .as_ref()
        .ok_or_else(|| entry_missing("vectors", Some(&rt.span)))?;
    let image = facts
        .image(slot)
        .ok_or_else(|| no_region(format!("image.{slot}")))?;
    let code_region = facts
        .region(&image.region)
        .ok_or_else(|| no_region(image.region.to_string()))?;
    let stack_region = facts
        .region(&stack_name)
        .ok_or_else(|| no_region(stack_name.to_string()))?;
    // An inverted region of the facts is refused, never wrapped (finding C2 of ~04Y1TJR).
    let Some(size) = stack_region.hi.checked_sub(stack_region.lo) else {
        return Err(no_region(format!(
            "region {stack_name} [{:#x}..{:#x}]",
            stack_region.lo, stack_region.hi
        )));
    };
    if stack_lo >= stack_hi || stack_hi > size {
        return Err(no_region(format!(
            "stack {stack_name}[{stack_lo:#x}..{stack_hi:#x}]"
        )));
    }
    if image.hi < image.lo || code_region.hi < code_region.lo {
        return Err(no_region(format!("image.{slot}")));
    }
    let ram_name = rt.frames.clone().unwrap_or_else(|| stack_name.clone());
    let load_name = rt
        .init
        .iter()
        .find_map(|i| match i {
            Init::Copy { from, .. } => Some(from.clone()),
            Init::Zero { .. } => None,
        })
        .unwrap_or_else(|| image.region.clone());

    let mut regions: Vec<Region> = vec![Region {
        name: code_region.name.clone(),
        space: code_region.space.clone(),
        lo: image.lo,
        hi: image.hi,
        caps: code_region.caps.clone(),
    }];
    for name in [&stack_name, &ram_name, &load_name] {
        if regions.iter().any(|r| &r.name == name) {
            continue;
        }
        let f = facts
            .region(name)
            .ok_or_else(|| no_region(name.to_string()))?;
        regions.push(Region {
            name: f.name.clone(),
            space: f.space.clone(),
            lo: f.lo,
            hi: f.hi,
            caps: f.caps.clone(),
        });
    }

    let code = code_region.name.clone();
    let place: BTreeMap<Symbol, Symbol> = [
        ("vectors", &code),
        ("code", &code),
        ("rodata", &code),
        ("data", &ram_name),
        ("data_load", &load_name),
        ("bss", &ram_name),
        ("noinit", &ram_name),
    ]
    .into_iter()
    .map(|(k, v)| (Symbol::new(k), v.clone()))
    .collect();

    Ok(RegionTable {
        arch: facts.arch().isa.clone(),
        regions,
        place,
        stack_region: stack_name,
        stack_size: stack_hi - stack_lo,
        stack_top: Some(stack_region.lo + stack_hi),
    })
}

/// An empty program decides nothing: its first open decision, `Q07216
/// decision_startup_identity_missing` (stage 0), at 1:1, with a note naming the lines a program
/// starts with (16.1, 16.2). It was a plain refusal of the `use` line, as if it might be valid.
fn empty_program(path: &str) -> ProgramFailure {
    ProgramFailure::User(vec![
        Diagnostic::new(code("Q07216"))
            .span(Span {
                file: path.to_owned(),
                line: 1,
                col: 1,
                end_line: 1,
                end_col: 2,
            })
            .note(
                "the program is empty; a program binds its board and decides its policy first: \
                 `use cuprite:<board>@<rev>.board_netlist as board;` and `policy { ..std.policy, \
                 startup.identity: unchecked assumed(because: \"..\", expires: \"<yyyy-mm-dd>\") }` \
                 (quartzite 16.1, 16.2)"
                    .to_owned(),
            ),
    ])
}

/// The alias of the program's `use` line, which the board is bound to: the first file that
/// writes one (N14-L443; `check_program` checks the others). Stage 1 errors are left to it; a
/// source this reading cannot take is a defect.
fn use_alias(sources: &[File<'_>]) -> Result<Symbol, ProgramFailure> {
    use regolith_syntax::{KeywordTable, Product, lower, parse};
    let (mut empty, mut first) = (true, None);
    for src in sources {
        let text = std::str::from_utf8(src.bytes)
            .map_err(|_| front_unsupported(format!("{}: source that is not UTF-8", src.path)))?;
        let q = Some(Product::Quartzite);
        let p = parse(text, q);
        let (ast, _) = lower(text, &p.cst, q, KeywordTable::builtin());
        empty &= ast.entries.is_empty();
        first.get_or_insert((src.path, text));
        if let Some(u) = ast.entries.iter().find_map(|e| e.use_header.as_ref()) {
            return match &u.alias {
                Some(a) => Ok(Symbol::new(a.as_str())),
                None => Err(front_at(
                    src.path,
                    text,
                    u.span,
                    "a `use` line without `as <alias>`; write `.. as board;`",
                )),
            };
        }
    }
    let Some((path, text)) = first else {
        return Err(front_unsupported("a program of 0 source files"));
    };
    if empty {
        return Err(empty_program(path));
    }
    Err(front_at(
        path,
        text,
        regolith_syntax::Span::new(0, 0),
        "a program of 0 `use` lines; this toolchain reads one, \
         `use cuprite:<board>@<rev>.board_netlist as <alias>;`",
    ))
}

/// A located refusal of the `use` line (decision N14-L417).
fn front_at(path: &str, text: &str, s: regolith_syntax::Span, what: &str) -> ProgramFailure {
    let index = regolith_syntax::LineIndex::new(text);
    let (a, b) = (index.line_col(s.start), index.line_col(s.end));
    ProgramFailure::Front(FrontDefect::UnsupportedAt(quartzite_front::Refusal {
        form: "use".to_owned(),
        span: Span {
            file: path.to_owned(),
            line: a.line,
            col: a.col,
            end_line: b.line,
            end_col: b.col,
        },
        what: what.to_owned(),
    }))
}

/// IC-OBJ's `StartupSpec` from the boot plan, each `init` step at the region the table places its
/// section kind in.
fn startup_spec(boot: &BootPlan, regions: &RegionTable) -> Result<StartupSpec, ProgramFailure> {
    let region_of = |kind: &Symbol| {
        regions
            .place
            .get(kind)
            .cloned()
            .ok_or_else(|| no_region(kind.as_str()))
    };
    let init = boot
        .init
        .iter()
        .map(|i| match i {
            Init::Zero { kind } => Ok(InitStep::Zero {
                region: region_of(kind)?,
            }),
            Init::Copy { kind, .. } => Ok(InitStep::Copy {
                region: region_of(kind)?,
            }),
        })
        .collect::<Result<Vec<_>, ProgramFailure>>()?;
    if boot.vectors.first().is_none_or(Option::is_none) {
        return Err(ProgramFailure::Mid(MidDefect::Internal(
            "the boot plan binds no reset slot".to_owned(),
        )));
    }
    Ok(StartupSpec {
        arch: boot.arch.clone(),
        space: boot.space.clone(),
        vectors: boot.vectors.clone(),
        early: boot.early.clone(),
        park: boot.park.clone(),
        init,
        entry: boot.entry.clone(),
        idle: match boot.idle {
            IdleMode::Wait => Idle::Wait,
            IdleMode::Spin => Idle::Spin,
        },
    })
}

/// The backstop of 20.4 `init:` after lowering (finding R1 of ~04Y1TJR; decision N14-Q265): an
/// image with a `bss` item needs `zero(.bss)`, one with a `data` item `copy(.data, ..)`; else
/// `Q34401 runtime_entry_missing` naming `init`. Stage 3 raises it first where a run keeps state.
fn init_covers(c: &Checked, units: &[LirUnit]) -> Result<(), ProgramFailure> {
    use quartzite_lir::DataKind;
    let Some(rt) = c.items.runtime.as_ref() else {
        return Ok(());
    };
    let has = |k: DataKind| units.iter().flat_map(|u| &u.data).any(|d| d.kind == k);
    let zero = rt
        .init
        .iter()
        .any(|i| matches!(i, Init::Zero { kind } if kind.as_str() == "bss"));
    let copy = rt
        .init
        .iter()
        .any(|i| matches!(i, Init::Copy { kind, .. } if kind.as_str() == "data"));
    if (has(DataKind::Bss) && !zero) || (has(DataKind::Data) && !copy) {
        return Err(entry_missing("init", Some(&rt.span)));
    }
    Ok(())
}

/// What `qz check` reports of a program that passed stages 0 to 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graphed {
    /// The `runtime:` line of the build report.
    pub ledger_line: String,
    /// Each claimed resource with an MMIO extent `[lo, hi)`, in ledger order.
    pub taken: Vec<(Symbol, u64, u64)>,
    /// The checks not run (`Graph::unchecked`).
    pub unchecked: Vec<&'static str>,
    /// The `unchecked claims:` line, when the program writes a claim (decision N14-L475).
    pub claims_line: Option<String>,
}

/// The name of the check not run on the test-level items of a member's `tests/` files.
const TEST_ITEMS: &str = "test_items";

/// The directory every source lies under: the longest common directory of their paths, which is
/// the member directory whenever the member has a source outside `tests/`.
fn member_dir(sources: &[File<'_>]) -> Vec<String> {
    let dirs: Vec<Vec<&str>> = sources
        .iter()
        .map(|f| {
            let mut c: Vec<&str> = f.path.split('/').collect();
            c.pop();
            c
        })
        .collect();
    let Some(first) = dirs.first() else {
        return Vec::new();
    };
    let mut n = first.len();
    for d in &dirs[1..] {
        n = n.min(first.iter().zip(d).take_while(|(a, b)| a == b).count());
    }
    first[..n].iter().map(|s| (*s).to_owned()).collect()
}

/// Whether a member source lies under the member's own `tests/` directory: its test-level items
/// add no image byte (decision N14-L420). A `tests/` deeper in the member is a program directory
/// like any other (finding R6 of ~04Y1TJR).
fn is_test_source(member: &[String], path: &str) -> bool {
    let c: Vec<&str> = path.split('/').collect();
    c.len() > member.len() + 1
        && c.iter().zip(member).all(|(a, b)| *a == b.as_str())
        && c[member.len()] == "tests"
}

/// The sources of a member that lie under its own `tests/` directory, in input order.
pub(crate) fn test_sources<'a>(sources: &[File<'a>]) -> Vec<File<'a>> {
    let member = member_dir(sources);
    sources
        .iter()
        .filter(|f| is_test_source(&member, f.path))
        .copied()
        .collect()
}

/// The lexical errors of a program source (`R10101 lexical_invalid`): a byte that is not UTF-8,
/// or one outside the lexical table of lithos 3.2 (a BOM among them). Raised before the `use`
/// line is read, so such a source is the user's error, never a refusal of the `use` line
/// (finding R5 of ~04Y1TJR).
fn lexical_errors(src: &File<'_>) -> Result<(), ProgramFailure> {
    use regolith_syntax::{Level, LineIndex, Product, parse};
    let text = std::str::from_utf8(src.bytes).map_err(|e| not_utf8(src, e.valid_up_to()))?;
    let p = parse(text, Some(Product::Quartzite));
    let index = LineIndex::new(text);
    let lexical = code("R10101");
    let errors: Vec<Diagnostic> = p
        .diagnostics
        .iter()
        .filter(|d| d.level() == Level::Error)
        .map(|d| d.to_diag(src.path, &index))
        .filter(|d| d.code() == lexical)
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ProgramFailure::User(errors))
    }
}

/// `R10101 lexical_invalid` at the first byte that is not UTF-8.
fn not_utf8(src: &File<'_>, valid_up_to: usize) -> ProgramFailure {
    use regolith_syntax::LineIndex;
    let head = std::str::from_utf8(&src.bytes[..valid_up_to]).unwrap_or_default();
    let at = LineIndex::new(head).line_col(u32::try_from(head.len()).unwrap_or(u32::MAX));
    ProgramFailure::User(vec![
        Diagnostic::new(code("R10101"))
            .span(Span {
                file: src.path.to_owned(),
                line: at.line,
                col: at.col,
                end_line: at.line,
                end_col: at.col + 1,
            })
            .note("a byte that is not UTF-8; delete it or save the file as UTF-8".to_owned()),
    ])
}

/// Stage 1 of a `tests/` source: it must lex, parse and lower (`R101xx`, `R102xx`). Its names are
/// then resolved by `check_test_names`; its items are not typed or run by this toolchain, and
/// `test_items` is named as not checked.
fn parse_test_source(src: &File<'_>) -> Result<(), ProgramFailure> {
    use regolith_syntax::{KeywordTable, Level, LineIndex, Product, lower, parse};
    let text = std::str::from_utf8(src.bytes).map_err(|e| not_utf8(src, e.valid_up_to()))?;
    let q = Some(Product::Quartzite);
    let p = parse(text, q);
    let index = LineIndex::new(text);
    let mut found = p.diagnostics.clone();
    if found.iter().all(|d| d.level() != Level::Error) {
        found.extend(lower(text, &p.cst, q, KeywordTable::builtin()).1);
    }
    let errors: Vec<Diagnostic> = found
        .iter()
        .filter(|d| d.level() == Level::Error)
        .map(|d| d.to_diag(src.path, &index))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ProgramFailure::User(errors))
    }
}

/// Check 4 of lithos 2.4.6 on a carry read by hand (decision N14-L418): a stored hash that does
/// not match the content is `R26004 carry_hand_edited`, at the `self_hash:` line of the carry.
fn hand_edited(file: &File<'_>, carry: &regolith_carry::Carry) -> Result<(), ProgramFailure> {
    let i = regolith_carry::integrity(carry);
    if i == regolith_carry::Integrity::Intact {
        return Ok(());
    }
    let line = String::from_utf8_lossy(file.bytes)
        .lines()
        .position(|l| l.starts_with("self_hash:"))
        .map_or(1, |k| k + 1);
    let line = u32::try_from(line).unwrap_or(1);
    let subject = carry.subject().to_owned();
    // This toolchain ships no `lithos adopt` or `lithos derive` (finding E13/W7 of ~04Y1TJR):
    // the fix it can name is the committed bytes.
    Err(ProgramFailure::User(vec![
        Diagnostic::new(code("R26004"))
            .arg("subject", subject.clone())
            .witness("subject", subject)
            .reason(if i == regolith_carry::Integrity::Malformed {
                "malformed"
            } else {
                "self_hash"
            })
            .fixit(regolith_diag::FixIt {
                text: format!(
                    "restore `{}` from version control (`git checkout -- {}`); this toolchain has no verb that rewrites a carry",
                    file.path, file.path
                ),
                replace: None,
            })
            .note(
                "the hash covers the whole carry, so it cannot name the edited line; the place is its `self_hash:` line"
                    .to_owned(),
            )
            .span(Span {
                file: file.path.to_owned(),
                line,
                col: 1,
                end_line: line,
                end_col: 10,
            }),
    ]))
}

/// Stages 0 to 3, shared by [`check_program_graph`] and [`build_program`]: the program sources
/// (a `tests/` source is parsed only), the facts, the carry, the board, the checked program and
/// its context graph, and whether a `tests/` source was set aside.
fn front_half<'a>(
    input: &ProgramInput<'a>,
    ceilings: Option<&Ceilings>,
) -> Result<
    (
        FactDb,
        quartzite_front::Board,
        Checked,
        quartzite_mid::Graph,
        bool,
    ),
    ProgramFailure,
> {
    let member = member_dir(input.sources);
    let (tests, program): (Vec<File<'a>>, Vec<File<'a>>) = input
        .sources
        .iter()
        .partition(|f| is_test_source(&member, f.path));
    let facts = compile_facts(input.facts)?;
    let [carry_file] = input.carries else {
        return Err(front_unsupported(format!(
            "a program of {} carries",
            input.carries.len()
        )));
    };
    let carry = regolith_carry::parse(carry_file.bytes, KindRegistry::builtin(), &[PROFILE_V1])
        .map_err(|e| ProgramFailure::User(vec![e.to_diag()]))?;
    hand_edited(carry_file, &carry)?;
    // The member's files are one program with one scope (decision N14-L443).
    for source in &program {
        lexical_errors(source)?;
    }
    let alias = use_alias(&program)?;
    let board = bind_board(&alias, &carry, &facts)?;
    let checked = check_program_under(input.program, &program, &board, &facts, ceilings)?;
    for t in &tests {
        parse_test_source(t)?;
    }
    // Every name a test uses resolves against the design (quartzite 28.4); the runner is not built.
    let unresolved = quartzite_front::check_test_names(&tests, &checked, &board, &facts);
    if !unresolved.is_empty() {
        return Err(ProgramFailure::User(unresolved));
    }
    let graph = context_graph(&checked, &board, &facts)?;
    Ok((facts, board, checked, graph, !tests.is_empty()))
}

/// A name that lives as long as the program: the set is the board's rows, a few dozen at most.
fn intern(name: String) -> &'static str {
    static NAMES: std::sync::Mutex<BTreeSet<&'static str>> = std::sync::Mutex::new(BTreeSet::new());
    let mut names = NAMES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(n) = names.get(name.as_str()) {
        return n;
    }
    let n: &'static str = Box::leak(name.into_boxed_str());
    names.insert(n);
    n
}

/// The graph's unchecked names, and `test_items` when a `tests/` source was set aside.
fn unchecked_of(
    graph: &quartzite_mid::Graph,
    board: &quartzite_front::Board,
    items: &quartzite_front::Items,
    tests: bool,
) -> Vec<&'static str> {
    let mut u = graph.unchecked().to_vec();
    // The claim items are read and carried, not proved (D7): each kind written is named.
    let claims = [
        ("unmodelled", !items.unmodelled.is_empty()),
        ("require", !items.requires.is_empty()),
        ("progress", !items.progress.is_empty()),
        ("variant", !items.variants.is_empty()),
    ];
    for (name, written) in claims {
        if written && !u.contains(&name) {
            u.push(name);
        }
    }
    // The H rows the board carry says were not run, beside `plant` and `require` (D8).
    u.extend(board.unchecked_rows().into_iter().map(intern));
    if tests && !u.contains(&TEST_ITEMS) {
        u.push(TEST_ITEMS);
    }
    u
}

/// Stages 0 to 3: [`build_program`] cut after `context_graph` (`qz check`; decision N14-L428).
/// Writes nothing and lowers nothing. A source under `tests/` is parsed and set aside
/// (N14-L420), and `test_items` is named as not checked.
///
/// # Errors
/// The first stage that fails, as a [`ProgramFailure`] (never `Build`).
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_slice_3_command_line_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/cli.rs::qz_check_on_the_example_exits_0_and_writes_no_file
pub fn check_program_graph(input: &ProgramInput<'_>) -> Result<Graphed, ProgramFailure> {
    check_reporting(input, "", None).map(|(g, _)| g)
}

/// [`check_program_graph`] with the `report` findings of a program that passes: `R25904
/// waiver_expired` for each waiver dated before `today` (`YYYY-MM-DD`).
pub(crate) fn check_reporting(
    input: &ProgramInput<'_>,
    today: &str,
    ceilings: Option<&Ceilings>,
) -> Result<(Graphed, Vec<Diagnostic>), ProgramFailure> {
    let (facts, board, checked, graph, tests) = front_half(input, ceilings)?;
    let graphed = graphed_of(&graph, &board, &checked, &facts, tests);
    Ok((graphed, expired_waivers(&checked, today)))
}

/// `qz check`: [`check_reporting`] and then every refusal `qz build` makes, found in one pass and
/// reported together (R1 of the stress synthesis). Lowering runs for each task, the shared unit and
/// each typed `fn` without stopping at the first refusal; when lowering passes, the rest of the
/// build runs (the init covers, the region table, the startup unit, then each unit through the
/// backend) and nothing is linked into a written file. What a build accepts is unchanged: the same
/// functions run, and the first refusal here is the one `build_reporting` returns.
///
/// # Errors
/// Every refusal found, never empty; the first is the one a build would stop at.
pub(crate) fn check_all_reporting(
    input: &ProgramInput<'_>,
    backend: &dyn Backend,
    table: &McTable,
    today: &str,
    ceilings: Option<&Ceilings>,
) -> Result<(Graphed, Vec<Diagnostic>), Vec<ProgramFailure>> {
    let one = |e: ProgramFailure| vec![e];
    let (facts, board, checked, graph, tests) = front_half(input, ceilings).map_err(one)?;
    let lowered = lower_all(&checked, &graph, &board, &facts).map_err(|all| {
        all.into_iter()
            .map(ProgramFailure::from)
            .collect::<Vec<_>>()
    })?;
    init_covers(&checked, &lowered.units).map_err(one)?;
    let regions = region_table(&checked, &facts).map_err(one)?;
    let spec = startup_spec(&lowered.boot, &regions).map_err(one)?;
    let mut units = Vec::with_capacity(lowered.units.len() + 1);
    units.push(startup_unit(&spec));
    units.extend(lowered.units);
    let rows = instruction_rows(&facts);
    let configured = backend.with_instructions(&rows);
    let backend = configured.as_deref().unwrap_or(backend);
    let graphed = graphed_of(&graph, &board, &checked, &facts, tests);
    let make_facts = |l: &Linked| image_facts(&spec, &regions, l, &graphed.unchecked);
    if let Err(e) = build_units_checked(
        &units,
        &lowered.foreign,
        backend,
        &regions,
        table,
        &make_facts,
    ) {
        let mut all = Vec::new();
        if matches!(e, BuildFailure::Backend(_))
            && let Ok(vb) = verify_all(&units, &lowered.foreign)
        {
            for u in &units {
                if let Err(b) = backend.lower(&vb, u, table) {
                    all.push(ProgramFailure::Build(BuildFailure::Backend(b)));
                }
            }
        }
        if all.is_empty() {
            all.push(ProgramFailure::Build(e));
        }
        return Err(all);
    }
    Ok((graphed, expired_waivers(&checked, today)))
}

/// The facts AN8 to AN11 read (N14-L523), from the build plan, the region table and the link's map,
/// never from the image. `None` for a profile the checks do not cover (AVR has no vector table of
/// words).
fn image_facts(
    spec: &StartupSpec,
    regions: &RegionTable,
    linked: &Linked,
    unchecked: &[&'static str],
) -> Option<quartzite_emit::ImageFacts> {
    if spec.arch.as_str().starts_with("avr") {
        return None;
    }
    let has = |r: &quartzite_link::Region, c: &str| r.caps.iter().any(|k| k.as_str().contains(c));
    let mut f = quartzite_emit::ImageFacts {
        regions: regions
            .regions
            .iter()
            .map(|r| quartzite_emit::ImageRegion {
                name: r.name.clone(),
                lo: r.lo,
                hi: r.hi,
                code: has(r, "x"),
                ram: has(r, "w"),
            })
            .collect(),
        map: linked.map.clone(),
        vectors: spec.vectors.clone(),
        early: spec.early.clone(),
        park: spec.park.clone(),
        entry: spec.entry.clone(),
        init: spec
            .init
            .iter()
            .map(|s| match s {
                InitStep::Zero { region } => quartzite_emit::ImageInit {
                    copy: false,
                    region: region.clone(),
                },
                InitStep::Copy { region } => quartzite_emit::ImageInit {
                    copy: true,
                    region: region.clone(),
                },
            })
            .collect(),
        data_load: regions
            .place
            .get(&Symbol::new("data_load"))
            .cloned()
            .unwrap_or_else(|| Symbol::new("")),
        extent_align: 4,
        unchecked: unchecked.iter().map(|s| (*s).to_owned()).collect(),
        boot_fetch: regions
            .place
            .get(&Symbol::new("vectors"))
            .and_then(|n| regions.regions.iter().find(|r| &r.name == n))
            .map(|r| r.lo),
    };
    // A debug build reads one test hook: `QZ_TEST_INJECT=corrupt_image` breaks a fact so the
    // self-check must refuse (a release build has none).
    #[cfg(debug_assertions)]
    if std::env::var_os("QZ_TEST_INJECT").is_some_and(|v| v == "corrupt_image") {
        f.map.stack.hi += 4;
    }
    Some(f)
}

/// What a program that passed stage 3 reports: the ledger, the claims of the board, the checks not run and the
/// `unchecked claims:` line.
fn graphed_of(
    graph: &quartzite_mid::Graph,
    board: &quartzite_front::Board,
    checked: &Checked,
    facts: &FactDb,
    tests: bool,
) -> Graphed {
    Graphed {
        ledger_line: graph.ledger_line(),
        taken: taken_of(graph),
        unchecked: unchecked_of(graph, board, &checked.items, tests),
        claims_line: crate::claims::claims_line(&checked.items, board, facts),
    }
}

/// The instruction rows of the architecture file, as the backend reads them.
fn instruction_rows(facts: &FactDb) -> Vec<InstructionRow> {
    facts
        .arch()
        .instructions
        .iter()
        .map(|i| InstructionRow {
            row: i.row.clone(),
            cycles_lo: i.cycles_lo,
            cycles_hi: i.cycles_hi,
        })
        .collect()
}

/// A lapsed waiver still waives; it is a fixed `report` outside `--release` (N14-L359).
fn expired_waivers(checked: &Checked, today: &str) -> Vec<Diagnostic> {
    let policy = &checked.items.policy;
    let site = format!(
        "{}:{}:{}",
        policy.span.file, policy.span.line, policy.span.col
    );
    policy
        .entries
        .iter()
        .filter_map(|e| match &e.value {
            PolicyValue::Waived { expires, .. } if expires.as_str() < today => Some(
                Diagnostic::new(code("R25904"))
                    .severity(Severity::Report)
                    .arg("site", site.clone())
                    .arg("slug", e.key.to_string())
                    .arg("date", expires.clone())
                    .span(policy.span.clone()),
            ),
            _ => None,
        })
        .collect()
}

/// Each claimed resource with an MMIO extent, in ledger order.
fn taken_of(graph: &quartzite_mid::Graph) -> Vec<(Symbol, u64, u64)> {
    graph
        .taken()
        .iter()
        .filter_map(|t| t.extent.map(|(lo, hi)| (t.resource.clone(), lo, hi)))
        .collect()
}

/// `compile_facts`, parse and accept the carry, `bind_board`, `check_program`, `context_graph`,
/// `lower`, `startup_unit`, `region_table`, `build_units`.
///
/// An open decision is refused with its code, never defaulted: `Q07216
/// decision_startup_identity_missing`, `R26344 waiver_ceiling_exceeded` (stage 0 to 2), `Q37202
/// decision_watchdog_missing`, `Q37203 decision_reset_cause_unread`, `Q37210 unsupervised_context`
/// (stage 3). A construct outside the subset is `ProgramFailure::Front(FrontDefect::UnsupportedAt)`
/// with its file, line, column and plain words.
///
/// # Errors
/// The first stage that fails, as a [`ProgramFailure`]. A carry that fails acceptance is
/// [`ProgramFailure::User`] with its kernel code (`R008xx`), before stage 1.
// frob:tests crates/quartzite/qz/tests/freeze.rs::the_seam_from_source_signatures_are_the_frozen_ones
// frob:tests crates/quartzite/qz/tests/source.rs::the_baseline_program_builds_to_a_verified_image
// frob:tests crates/quartzite/qz/tests/source.rs::blinky_builds_to_a_verified_image
pub fn build_program(
    input: &ProgramInput<'_>,
    backend: &dyn Backend,
    table: &McTable,
) -> Result<Built, ProgramFailure> {
    build_reporting(input, backend, table, "", None).map(|(b, _)| b)
}

/// [`build_program`] with the `report` findings of [`check_reporting`].
pub(crate) fn build_reporting(
    input: &ProgramInput<'_>,
    backend: &dyn Backend,
    table: &McTable,
    today: &str,
    ceilings: Option<&Ceilings>,
) -> Result<(Built, Vec<Diagnostic>), ProgramFailure> {
    let (facts, board, checked, graph, tests) = front_half(input, ceilings)?;
    let lowered = lower(&checked, &graph, &board, &facts)?;
    init_covers(&checked, &lowered.units)?;
    let regions = region_table(&checked, &facts)?;
    let spec = startup_spec(&lowered.boot, &regions)?;

    let mut units = Vec::with_capacity(lowered.units.len() + 1);
    units.push(startup_unit(&spec));
    units.extend(lowered.units);
    let rows = instruction_rows(&facts);
    let configured = backend.with_instructions(&rows);
    let backend = configured.as_deref().unwrap_or(backend);
    let g = graphed_of(&graph, &board, &checked, &facts, tests);
    let make_facts = |l: &Linked| {
        // Test hook (debug builds): `SKIP_LAYOUT` lets a test obtain the image of a build whose
        // layout checks AN8 to AN11 would refuse, to corrupt it by hand.
        #[cfg(debug_assertions)]
        if SKIP_LAYOUT.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        image_facts(&spec, &regions, l, &g.unchecked)
    };
    let (linked, self_check) = build_units_checked(
        &units,
        &lowered.foreign,
        backend,
        &regions,
        table,
        &make_facts,
    )
    .map_err(ProgramFailure::Build)?;
    let reports = expired_waivers(&checked, today);
    // The masked regions of the `lock` bodies follow the lines the claims solved (21.1, N14-L468).
    let ledger_line = std::iter::once(graph.ledger_line())
        .chain(lowered.regions)
        .collect::<Vec<_>>()
        .join("\n");
    let facts_of_built = image_facts(&spec, &regions, &linked, &g.unchecked);
    let built = Built {
        units,
        foreign: lowered.foreign,
        regions,
        linked,
        ledger_line,
        taken: g.taken,
        unchecked: g.unchecked,
        claims_line: g.claims_line,
        self_check,
        image_facts: facts_of_built,
    };
    Ok((built, reports))
}

/// Test hook (debug builds): while set, the layout checks AN8 to AN11 do not gate the build, so a
/// test can take the image of a build they would refuse and corrupt it by hand.
#[cfg(debug_assertions)]
pub static SKIP_LAYOUT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
