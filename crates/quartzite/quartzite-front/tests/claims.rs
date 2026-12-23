//! The claim items of quartzite 35 (CANON K34): `unmodelled` sets (top level and task body),
//! `require`, `progress`, `variant` and the `window` clause of `supervise`, read and carried by
//! `check_program` over the blinky program with the claims added.

use std::path::{Path, PathBuf};

use quartzite_front::{
    Band, BenchScope, Board, Ceilings, FactDb, File, FrontFailure, Items, Retire, Term, TermKind,
    TermSource, bind_board, check_program, check_program_under, compile_facts,
};
use regolith_carry::{KindRegistry, PROFILE_V1, parse};
use regolith_diag::Symbol;
use regolith_num::Exact;

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn world() -> (FactDb, Board) {
    world_with(false)
}

/// `no_window`: the `iwdg_v1` facts without their `window` sequence (a watchdog with no window
/// register).
fn world_with(no_window: bool) -> (FactDb, Board) {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("utf-8");
    let paths: Vec<&str> = toml
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .collect();
    let bytes: Vec<(&str, Vec<u8>)> = paths
        .iter()
        .map(|p| {
            let mut b = read(p);
            if no_window && p.contains("iwdg_v1") {
                let t = String::from_utf8(b).expect("utf-8");
                b = t
                    .lines()
                    .filter(|l| !l.starts_with("sequence window"))
                    .collect::<Vec<_>>()
                    .join("\n")
                    .into_bytes();
            }
            (*p, b)
        })
        .collect();
    let files: Vec<File<'_>> = bytes
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    let facts = compile_facts(&files).expect("facts");
    let carry = parse(&read(CARRY), KindRegistry::builtin(), &[PROFILE_V1]).expect("carry");
    let board = bind_board(&Symbol::new("board"), &carry, &facts).expect("board");
    (facts, board)
}

/// The blinky source with `from` replaced by `to`.
fn with(from: &str, to: &str) -> String {
    let src = String::from_utf8(read(BLINKY))
        .expect("utf-8")
        .replace("\r\n", "\n");
    assert!(src.contains(from), "{from}");
    src.replacen(from, to, 1)
}

fn check(src: &str) -> Result<Items, FrontFailure> {
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items)
}

fn tail(items: &str) -> String {
    with("supervise root", &format!("{items}\nsupervise root"))
}

fn codes(got: Result<Items, FrontFailure>) -> Vec<String> {
    match got {
        Err(FrontFailure::User(ds)) => ds.iter().map(|d| d.code().to_string()).collect(),
        other => panic!("want findings, got {other:?}"),
    }
}

const SET: &str = r#"unmodelled eps {
    d: delay on v = band(1us..=3us) source("bench note") retire: bench(rig_a),
    g: gain on v = band(+-2%) source(proof(p.q)) retire: proof,
    k: param on v = band(a.b) source(c.d) retire: identify(fit_a),
    e: add_out on v = band(expr(0.5 * x)) source("s") retire: sim corrects #fit=3 because "drift",
    z: dyn on v = derived source("s") retire: twin,
    x = board.other.terms.t,
}"#;

#[test]
fn a_top_level_set_is_read_and_carried_term_by_term() {
    let items = check(&tail(SET)).expect("reads");
    let [s] = items.unmodelled.as_slice() else {
        panic!("one set")
    };
    assert_eq!((s.name.as_str(), s.owner.as_ref()), ("eps", None));
    assert_eq!(s.terms.len(), 6);
    let Term::Declared {
        kind,
        band,
        source,
        retire,
        ..
    } = &s.terms[0]
    else {
        panic!("declared")
    };
    assert_eq!(*kind, TermKind::Delay);
    assert_eq!(*band, Band::Range("1us".into(), "3us".into()));
    assert_eq!(*source, TermSource::Text("bench note".into()));
    assert_eq!(*retire, Retire::Bench(Symbol::new("rig_a")));
    let Term::Declared {
        band,
        source,
        retire,
        ..
    } = &s.terms[1]
    else {
        panic!("declared")
    };
    assert_eq!(*band, Band::Sym("2%".into()));
    assert_eq!(*source, TermSource::Proof("p.q".into()));
    assert_eq!(*retire, Retire::Proof);
    let Term::Declared {
        band,
        source,
        retire,
        ..
    } = &s.terms[2]
    else {
        panic!("declared")
    };
    assert_eq!(*band, Band::Field(vec![Symbol::new("a"), Symbol::new("b")]));
    assert_eq!(
        *source,
        TermSource::Path(vec![Symbol::new("c"), Symbol::new("d")])
    );
    assert_eq!(*retire, Retire::Identify(Symbol::new("fit_a")));
    let Term::Declared { band, corrects, .. } = &s.terms[3] else {
        panic!("declared")
    };
    assert!(matches!(band, Band::Expr(_)));
    assert_eq!(corrects.as_deref(), Some("#fit=3 because \"drift\""));
    let Term::Declared { band, .. } = &s.terms[4] else {
        panic!("declared")
    };
    assert_eq!(*band, Band::Derived);
    assert!(matches!(&s.terms[5], Term::Cited { .. }));
}

#[test]
fn a_set_in_a_task_body_is_owned_by_its_task() {
    let src = with(
        "static on: bool = false; on = not on;",
        "static on: bool = false;\n    unmodelled blink_eps { d: delay on v = band(1us..=2us) source(\"s\") retire: sim }\n    on = not on;",
    );
    let items = check(&src).expect("reads");
    let [s] = items.unmodelled.as_slice() else {
        panic!("one set")
    };
    assert_eq!(s.owner.as_ref().map(Symbol::as_str), Some("blink"));
    assert_eq!(items.tasks.len(), 1);
}

#[test]
fn require_progress_and_variant_are_read_and_carried() {
    let src = tail(&format!(
        "{SET}\n\
         require bounded: v < 3A over [0s, 1s] at tick observe [v, i] evidence rig proved_by p.q proves c.d;\n\
         progress alive: on v within 2ms when on;\n\
         variant slow within(eps);\n\
         variant any within(derived);"
    ));
    let items = check(&src).expect("reads");
    let [r] = items.requires.as_slice() else {
        panic!("one require")
    };
    assert_eq!(r.name.as_str(), "bounded");
    assert_eq!(r.pred, "v < 3A");
    assert_eq!(r.over.as_deref(), Some("[0s, 1s]"));
    assert_eq!(r.at.as_deref(), Some("tick"));
    assert_eq!(r.observe.len(), 2);
    assert_eq!(r.evidence.as_ref().map(Symbol::as_str), Some("rig"));
    assert_eq!(r.proved_by.as_deref(), Some("p.q"));
    assert_eq!(r.proves.as_deref(), Some("c.d"));
    let [p] = items.progress.as_slice() else {
        panic!("one progress")
    };
    assert_eq!(p.observable.as_str(), "v");
    assert_eq!(p.within_s, Exact::ratio(1, 500).expect("ratio"));
    assert_eq!(p.when.as_deref(), Some("on"));
    let [a, b] = items.variants.as_slice() else {
        panic!("two variants")
    };
    assert_eq!(a.eps.as_ref().map(Symbol::as_str), Some("eps"));
    assert_eq!(b.eps, None);
}

#[test]
fn a_variant_within_nothing_is_r26324() {
    assert_eq!(
        codes(check(&tail("variant v within(missing);"))),
        ["R26324"]
    );
}

#[test]
fn a_never_retired_term_is_r26327() {
    let set = |r: &str| {
        tail(&format!(
            "unmodelled s {{ t: delay on v = band(1us..=2us) source(\"s\") retire: {r} }}"
        ))
    };
    assert_eq!(codes(check(&set("never"))), ["R26327"]);
    assert_eq!(codes(check(&set("closed(derived)"))), ["R26327"]);
}

/// `check_program_under` a workspace whose `[bench_scopes]` declares `scopes` (N14-L504).
fn under(src: &str, scopes: &[(&str, BenchScope)]) -> Result<Items, FrontFailure> {
    let (facts, board) = world();
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    let ceilings = Ceilings {
        waivers: 99,
        dep_waivers: 99,
        retire_waivers: 99,
        min_serials: 1,
        retire_age_report_days: 9999,
        bench_scopes: scopes.iter().map(|(n, s)| ((*n).to_owned(), *s)).collect(),
    };
    check_program_under(
        &Symbol::new("blinky"),
        &files,
        &board,
        &facts,
        Some(&ceilings),
    )
    .map(|c| c.items)
}

const DYN_BENCH: &str =
    "unmodelled s { t: dyn on v = band(1us..=2us) source(\"s\") retire: bench(dyno) }";

// N14-L504: a bench on a `dyn` term names a declared article scope; undeclared refuses.
#[test]
fn a_dyn_bench_on_an_undeclared_scope_is_r26327() {
    let src = tail(DYN_BENCH);
    // No manifest, an empty table and another scope's name: undeclared.
    assert_eq!(codes(check(&src)), ["R26327"]);
    assert_eq!(codes(under(&src, &[])), ["R26327"]);
    assert_eq!(
        codes(under(&src, &[("other", BenchScope::Article)])),
        ["R26327"]
    );
}

#[test]
fn a_dyn_bench_on_a_rig_scope_is_r26327() {
    let src = tail(DYN_BENCH);
    assert_eq!(codes(under(&src, &[("dyno", BenchScope::Rig)])), ["R26327"]);
}

#[test]
fn a_dyn_bench_on_an_article_scope_is_accepted() {
    let src = tail(DYN_BENCH);
    under(&src, &[("dyno", BenchScope::Article)]).expect("an article scope retires a dyn term");
}

#[test]
fn a_delay_term_never_reads_the_bench_scopes() {
    let delay =
        tail("unmodelled s { t: delay on v = band(1us..=2us) source(\"s\") retire: bench(dyno) }");
    under(&delay, &[]).expect("a delay term retires at any bench");
}

#[test]
fn a_band_of_no_width_is_r26328() {
    let set = |b: &str| {
        tail(&format!(
            "unmodelled s {{ t: delay on v = band({b}) source(\"s\") retire: sim }}"
        ))
    };
    assert_eq!(codes(check(&set("+-0us"))), ["R26328"]);
    assert_eq!(codes(check(&set("2us..=2us"))), ["R26328"]);
}

#[test]
fn a_malformed_claim_is_r10201() {
    for bad in [
        "unmodelled s { t: wobble on v = derived source(\"s\") retire: sim }",
        "unmodelled s { t: delay v = derived source(\"s\") retire: sim }",
        "unmodelled s { t: delay on v = derived retire: sim }",
        "unmodelled s { t: delay on v = derived source(\"s\") retire: hope }",
        "progress p: on v;",
        "variant v;",
        "require r: ;",
    ] {
        assert_eq!(codes(check(&tail(bad))), ["R10201"], "{bad}");
    }
}

#[test]
fn a_cited_term_names_the_board() {
    let got = check(&tail("unmodelled s { x = other.terms.t }"));
    assert_eq!(codes(got), ["R20201"]);
}

#[test]
fn the_window_clause_is_a_ratio_and_the_iwdg_has_no_register_for_it_to_name_a_percent() {
    // The iwdg_v1 facts carry a window register (RM0440 35.4.5), so the clause reads.
    let src = with("startup 1.5s {", "startup 1.5s window 50% {");
    let items = check(&src).expect("reads");
    let root = items.root.expect("root");
    assert_eq!(root.window, Some(Exact::ratio(1, 2).expect("ratio")));
}

#[test]
fn a_window_on_a_watchdog_with_no_window_register_is_q07009() {
    let (facts, board) = world_with(true);
    let src = with("startup 1.5s {", "startup 1.5s window 50% {");
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    let got = check_program(&Symbol::new("blinky"), &files, &board, &facts).map(|c| c.items);
    assert_eq!(codes(got), ["Q07009"]);
    // the same program without the clause checks
    let src = with("startup 1.5s {", "startup 1.5s {");
    let files = [File {
        path: "blinky.qz",
        bytes: src.as_bytes(),
    }];
    check_program(&Symbol::new("blinky"), &files, &board, &facts).expect("checks");
}
