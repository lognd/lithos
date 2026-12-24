//! Freeze test of IC-QZ, the `qz` seam from source (lithos 14.4.2 item 1; decision N14-L412): the two
//! signatures, as function pointers, and the command line of slice 3 (decision N14-L428). No
//! frozen function is called.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use quartzite_corpus::{self as corpus, CaseKind};
use quartzite_front::{Board, Checked, FactDb, File, bind_board, check_program, compile_facts};
use quartzite_link::RegionTable;
use quartzite_mc::{McTable, thumb};
use quartzite_native::native_thumb;
use quartzite_obj::Backend;
use qz::{Built, ProgramFailure, ProgramInput, build_program, region_table};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::{ExitClass, Symbol};

/// The files of the from-source case `e2e/blinky`, as `(program, sources, carries, facts)`.
type Blinky = (
    String,
    Vec<(String, Vec<u8>)>,
    Vec<(String, Vec<u8>)>,
    Vec<(String, Vec<u8>)>,
);

fn blinky() -> Blinky {
    let case = corpus::find(CaseKind::E2eSource, "blinky").expect("e2e/blinky");
    let st = corpus::read_source(&case.path).expect("source.toml");
    let read = |list: &[String]| -> Vec<(String, Vec<u8>)> {
        list.iter()
            .map(|p| {
                let bytes = std::fs::read(corpus::repo_root().join(p)).expect("a case file");
                (p.clone(), bytes)
            })
            .collect()
    };
    (
        st.program.clone(),
        read(&st.sources),
        read(&st.carries),
        read(&st.facts),
    )
}

fn refs(v: &[(String, Vec<u8>)]) -> Vec<File<'_>> {
    v.iter().map(|(p, b)| File { path: p, bytes: b }).collect()
}

/// `build_program` over `e2e/blinky`, its carries replaced by `carries` when given.
fn build_blinky(carries: Option<&[(String, Vec<u8>)]>) -> Result<Built, ProgramFailure> {
    let (program, sources, own, facts) = blinky();
    let program = Symbol::new(program.as_str());
    let (s, k, f) = (refs(&sources), refs(carries.unwrap_or(&own)), refs(&facts));
    build_program(
        &ProgramInput {
            program: &program,
            sources: &s,
            carries: &k,
            facts: &f,
        },
        &native_thumb(),
        thumb(),
    )
}

/// The stage 0 to 2 result of `e2e/blinky`: its facts, board and checked program.
fn checked_blinky() -> (Checked, Board, FactDb) {
    let (program, sources, carries, facts) = blinky();
    let f = refs(&facts);
    let db = compile_facts(&f).expect("the G474 facts compile");
    let carry = parse(&carries[0].1, KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
    let board = bind_board(&Symbol::new("board"), &carry, &db).expect("board binds");
    let s = refs(&sources);
    let checked =
        check_program(&Symbol::new(program.as_str()), &s, &board, &db).expect("blinky checks");
    (checked, board, db)
}

#[test]
fn the_seam_from_source_signatures_are_the_frozen_ones() {
    let _: fn(&Checked, &FactDb) -> Result<RegionTable, ProgramFailure> = region_table;
    let _: fn(&ProgramInput<'_>, &dyn Backend, &McTable) -> Result<Built, ProgramFailure> =
        build_program;

    // Behaviour: the checked blinky yields a region table, and the build over the same files
    // is a verified image whose unit 0 is `startup`.
    let (checked, _board, db) = checked_blinky();
    let table = region_table(&checked, &db).expect("blinky's region table");
    let built = build_blinky(None).expect("e2e/blinky builds");
    assert_eq!(built.units[0].name.as_str(), "startup");
    assert_eq!(
        built.regions, table,
        "the build links the table the seam derives"
    );
    // Fail closed: the same program without its board carry is refused, never built.
    match build_blinky(Some(&[])) {
        Err(ProgramFailure::Front(d)) => {
            assert!(format!("{d:?}").contains("0 carries"), "{d:?}");
        }
        other => panic!("blinky without its carry: want a refusal at stage 0, got {other:?}"),
    }
}

/// The command line of slice 3 (decision N14-L428): every public function bound to its frozen
/// type; none is called, since every body is `todo!()`.
#[test]
fn the_slice_3_command_line_signatures_are_the_frozen_ones() {
    use std::path::{Path, PathBuf};

    use qz::{
        ArgFailure, Args, Graphed, LoadFailure, Loaded, Rendered, RunOutcome, Selected, artifacts,
        check_program_graph, find_root, load_workspace, parse_args, render, run, select_program,
    };
    use regolith_diag::Registry;

    let _: fn(&[String]) -> Result<Args, ArgFailure> = parse_args;
    let _: fn(&Path) -> Result<PathBuf, LoadFailure> = find_root;
    let _: fn(&Path) -> Result<Loaded, LoadFailure> = load_workspace;
    let _: for<'a> fn(&'a Loaded, Option<&str>) -> Result<Selected<'a>, LoadFailure> =
        select_program;
    let _: fn(&ProgramInput<'_>) -> Result<Graphed, ProgramFailure> = check_program_graph;
    let _: fn(&RunOutcome, qz::Format, &Registry) -> Rendered = render;
    let _: fn(&Built, &Symbol, &str) -> Vec<(String, Vec<u8>)> = artifacts;
    let _: fn(&[String], &Path) -> Rendered = run;
    let _: for<'b> fn(&'b Selected<'static>) -> ProgramInput<'b> = Selected::input;

    // Behaviour, fail closed: a verb outside the grammar is `M00104`.
    match parse_args(&["frobnicate".to_owned()]) {
        Err(ArgFailure::User(ds)) => {
            assert_eq!(ds.len(), 1, "one diagnostic: {ds:?}");
            assert_eq!(ds[0].code().to_string(), "M00104");
        }
        other => panic!("`qz frobnicate`: want ArgFailure::User, got {other:?}"),
    }
    let args = parse_args(&["check".to_owned(), "--format".to_owned(), "json".to_owned()])
        .expect("`qz check --format json` parses");
    assert_eq!(args.format, qz::Format::Json);
    assert!(!args.deny_unchecked);
}

/// Fail closed: a directory that is not there is no workspace, and `run` over it exits above
/// class 0 with the refusal printed.
#[test]
fn a_missing_workspace_is_refused_by_the_command_line() {
    use qz::{LoadFailure, find_root, load_workspace, run};

    let gone = std::env::temp_dir().join("qz_freeze_no_such_workspace_dir");
    assert!(!gone.exists(), "the probe directory must not exist");
    assert!(matches!(find_root(&gone), Err(LoadFailure::User(_))));
    assert!(matches!(load_workspace(&gone), Err(LoadFailure::User(_))));
    let out = run(&["frobnicate".to_owned()], &gone);
    assert_ne!(out.exit, ExitClass::Success, "{out:?}");
    assert!(!out.stdout.is_empty(), "the refusal is printed");
}

/// IC-QZ bump N14-L503 (records N14-L502, additive): `Args.deny_unchecked`, the opt-in
/// `--deny-unchecked` flag of `check` and `build`. A frozen field set is written out whole.
#[test]
fn the_deny_unchecked_flag_is_a_frozen_field_of_args() {
    let _ = |a: qz::Args| {
        let qz::Args {
            verb: _,
            format: _,
            workspace: _,
            deny_unchecked: _,
        } = a;
    };
    assert!(std::any::type_name::<qz::Args>().ends_with("Args"));
}

/// The IC-QZ block of lithos 14.4 is the contract text: it must name every additive decision row
/// since the slice 3 freeze (N14-L428), by number, so the block and the stubs do not drift.
#[test]
fn the_ic_qz_block_names_every_bump_since_the_slice_3_freeze() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let path = root.join("docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md");
    let text = std::fs::read_to_string(&path).expect("read 14.4");
    let start = text.find("### IC-QZ (").expect("IC-QZ block");
    let end = text[start..]
        .find("\n### IC-")
        .map_or(text.len(), |n| start + n);
    let block = &text[start..end];
    for row in [
        "N14-L503", "N14-L448", "N14-L449", "N14-L450", "N14-L451", "N14-L452", "N14-L453",
        "N14-L454", "N14-L457", "N14-L459", "N14-L460", "N14-L461", "N14-L462", "N14-L466",
        "N14-L467", "N14-L468", "N14-L469", "N14-L470", "N14-L472", "N14-L476", "N14-L477",
        "N14-L478", "N14-L484", "N14-L485", "N14-L492", "N14-L494", "N14-L497", "N14-L502",
    ] {
        assert!(
            block.contains(row),
            "the IC-QZ block of 14.4 does not name {row}"
        );
    }
    // The one non-additive change since N14-L428 (Board::sysclk_hz, N14-L503): the contract text
    // states the real, fail-closed signature and no longer the removed `(&self, mode)` one.
    assert!(
        text.contains("pub fn sysclk_hz(&self) -> Result<Option<Exact>, FrontFailure>;"),
        "14.4 does not state the real Board::sysclk_hz signature"
    );
    assert!(
        !text.contains("pub fn sysclk_hz(&self, mode: &Symbol) -> Option<Exact>;"),
        "14.4 still states the removed Board::sysclk_hz signature"
    );
    for item in [
        "dec: u8",
        "deny_unchecked",
        "Expr::CmpU",
        "LetValue::Spi",
        "SharedItem",
        "ConstVal::Fixed",
    ] {
        assert!(
            block.contains(item),
            "the IC-QZ block of 14.4 does not list `{item}`"
        );
    }
}
