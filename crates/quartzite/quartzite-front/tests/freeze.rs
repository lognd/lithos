//! Freeze test of IC-QZ, `quartzite-front` (lithos 14.4.2 item 1; decision N14-L412): every public
//! signature, as a function pointer. It compiles or the contract moved; it calls nothing, since
//! every body is `todo!()`.

// A frozen signature is written out whole; factoring it into aliases would hide the contract.
#![allow(clippy::type_complexity)]

use quartzite_front::{
    ArchFacts, Band, Board, BodyBound, BodyField, BodySite, CacheFact, Checked, ClockPlan,
    ConstItem, ConstVal, DeclTy, DivideFact, Expr, FactDb, File, FnIr, FnItem, FnNode, FnOp,
    FnRound, FnSummary, FrontFailure, ImageFact, IrParam, Items, ParamTy, PeripheralFact, PinFact,
    Progress, Ratio, Refusal, RegionFact, RegisterFact, Require, ResetCauseFact, Retire, Rich,
    Root, Run, Runtime, SeqRef, SequenceFact, Stmt, Term, TermKind, TermSource, UnmodelledSet,
    UnusedMode, Variant, VectorFact, bind_board, check_program, check_test_names, compile_facts,
};
use regolith_carry::Carry;
use regolith_diag::{Diagnostic, Span, Symbol};
use regolith_num::Exact;
use regolith_tir::FactBase;

const SOURCE_TOML: &str = "conformance/quartzite/_toolchain/e2e/blinky/source.toml";
const CARRY: &str = "conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart";
const BLINKY: &str = "examples/blinky/blinky/blinky.qz";

fn read(rel: &str) -> Vec<u8> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(rel);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// The fact files the blinky case names, compiled.
fn facts() -> FactDb {
    let toml = String::from_utf8(read(SOURCE_TOML)).expect("utf-8");
    let files: Vec<(String, Vec<u8>)> = toml
        .lines()
        .filter_map(|l| l.trim().strip_prefix('"')?.split('"').next())
        .filter(|p| {
            std::path::Path::new(p)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("qzp") || e.eq_ignore_ascii_case("qzf"))
        })
        .map(|p| (p.to_owned(), read(p)))
        .collect();
    let refs: Vec<File<'_>> = files
        .iter()
        .map(|(p, b)| File { path: p, bytes: b })
        .collect();
    compile_facts(&refs).expect("the blinky facts compile")
}

fn carry() -> Carry {
    regolith_carry::parse(
        &read(CARRY),
        regolith_carry::KindRegistry::builtin(),
        &[regolith_carry::PROFILE_V1],
    )
    .expect("the sensor_board carry is accepted")
}

fn codes(f: FrontFailure) -> Vec<String> {
    match f {
        FrontFailure::User(ds) => ds.iter().map(|d| d.code().to_string()).collect(),
        FrontFailure::Defect(d) => panic!("a defect, not a user diagnostic: {d:?}"),
    }
}

#[test]
fn the_fact_compiler_signatures_are_the_frozen_ones() {
    let _: fn(&[File<'_>]) -> Result<FactDb, FrontFailure> = compile_facts;
    let _: fn(&FactDb) -> &ArchFacts = FactDb::arch;
    let _: fn(&FactDb) -> &Symbol = FactDb::part;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a RegionFact> = FactDb::region;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a ImageFact> = FactDb::image;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a VectorFact> = FactDb::vector;
    let _: fn(&FactDb) -> u32 = FactDb::vector_words;
    let _: fn(&FactDb, u32) -> Option<u64> = FactDb::level_value;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a PeripheralFact> = FactDb::peripheral;
    let _: for<'a> fn(&'a FactDb, &Symbol, &Symbol) -> Option<&'a RegisterFact> = FactDb::register;
    let _: for<'a> fn(&'a FactDb, &Symbol, &Symbol) -> Option<&'a SequenceFact> = FactDb::sequence;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a CacheFact> = FactDb::cache;
    let _: fn(&FactDb) -> Option<&ResetCauseFact> = FactDb::reset_cause;
    let _: fn(&FactDb) -> Option<&Runtime> = FactDb::runtime_default;
    let _: for<'a> fn(&'a FactDb, &Exact) -> Result<&'a ClockPlan, Vec<Diagnostic>> =
        FactDb::clock_plan;
    // IC-QZ bump ~QN4FGE8 (N14-Q253, N14-Q254, N14-Q256).
    let _: for<'a> fn(&'a FactDb, &Symbol, &Symbol) -> Option<&'a DivideFact> = FactDb::divide;
    let _: fn(&FactDb, &Symbol) -> bool = FactDb::is_for;
    // IC-QZ bump ~G1W6MVX (N14-L416): the part's caches, for `Q34401` on a missing `cache:`.
    let _: fn(&FactDb) -> &[CacheFact] = FactDb::caches;
    // IC-QZ bump ~6698J3F (N14-Q288): pin alternate functions, the dead-time grid, generators.
    let _: fn(&FactDb, &Symbol, &Symbol) -> Option<u8> = FactDb::pin_af;
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a quartzite_front::DeadTimeFact> =
        FactDb::dead_time;
    let _: for<'a> fn(&'a FactDb, &Symbol, &Symbol) -> Option<&'a quartzite_front::GeneratorFact> =
        FactDb::generator;
    // IC-QZ bump ~XPF5X4A (N14-Q290, D11, D14): where a block's results are read, and the transfer
    // fields of a sense chain.
    let _: for<'a> fn(&'a FactDb, &Symbol) -> Option<&'a quartzite_front::ResultFact> =
        FactDb::results;
    let _: for<'a> fn(
        &'a quartzite_front::SenseChain,
        Option<u32>,
    ) -> Result<&'a quartzite_front::ChainMap, String> = quartzite_front::SenseChain::map_for;

    // Behaviour: the blinky facts compile, and a lookup of a name no fact states is `None`.
    let db = facts();
    assert!(!db.part().as_str().is_empty(), "the part is named");
    assert!(db.vector_words() > 0, "the part has a vector table");
    assert!(db.region(&Symbol::new("no_such_region")).is_none());
    assert!(db.peripheral(&Symbol::new("no_such_peripheral")).is_none());
    // Fail closed: a fact file that is not valid is refused with a diagnostic, never skipped.
    let bad = [File {
        path: "bad.qzp",
        bytes: b"not a fact file {{{",
    }];
    match compile_facts(&bad) {
        Err(FrontFailure::Defect(d)) => {
            assert!(format!("{d:?}").contains("the fact form `not`"), "{d:?}");
        }
        other => panic!("garbage must be refused as an unread fact form, got {other:?}"),
    }
}

#[test]
fn the_board_binding_signatures_are_the_frozen_ones() {
    let _: fn(&Symbol, &Carry, &FactDb) -> Result<Board, FrontFailure> = bind_board;
    let _: fn(&Board) -> &Symbol = Board::alias;
    let _: fn(&Board) -> &Symbol = Board::mcu;
    let _: fn(&Board) -> &Symbol = Board::mcu_identity;
    let _: for<'a> fn(&'a Board, &Symbol) -> Option<&'a PinFact> = Board::pin;
    let _: fn(&Board) -> Option<UnusedMode> = Board::unused;
    let _: fn(&Board) -> bool = Board::has_identity;
    let _: fn(&Board) -> Result<Option<Exact>, FrontFailure> = Board::sysclk_hz;
    let _: fn(&Board) -> &FactBase = Board::fact_base;

    // Behaviour: the sensor_board carry binds to the blinky facts; a carry whose kind is not
    // registered is refused `R00803` before any stage 1 work.
    let db = facts();
    let b = bind_board(&Symbol::new("board"), &carry(), &db).expect("the board binds");
    assert_eq!(b.alias().as_str(), "board");
    assert_eq!(b.mcu().as_str(), "u2");
    assert_eq!(b.pin(&Symbol::new("led")).map(|p| p.bit), Some(5));
    assert!(b.pin(&Symbol::new("no_such_net")).is_none());
    assert_eq!(
        b.sysclk_hz().expect("one run clock"),
        Some(Exact::from_int(170_000_000))
    );
    let mut c = carry();
    c.header_mut().set("kind", "NoSuchKind@1");
    assert_eq!(
        codes(bind_board(&Symbol::new("board"), &c, &db).expect_err("refused")),
        ["R00803"]
    );
}

#[test]
fn the_check_program_signature_is_the_frozen_one() {
    let _: fn(&Symbol, &[File<'_>], &Board, &FactDb) -> Result<Checked, FrontFailure> =
        check_program;

    // Behaviour: the blinky program checks to one program name with tasks; with its source cut
    // to nothing, `check_program` returns a refusal and not a program.
    let db = facts();
    let board = bind_board(&Symbol::new("board"), &carry(), &db).expect("the board binds");
    let src = read(BLINKY);
    let ok = check_program(
        &Symbol::new("blinky"),
        &[File {
            path: "blinky.qz",
            bytes: &src,
        }],
        &board,
        &db,
    )
    .expect("blinky checks");
    assert_eq!(ok.program.as_str(), "blinky");
    assert!(!ok.items.tasks.is_empty(), "blinky has a task");
    assert!(ok.items.runtime.is_some(), "blinky has a runtime block");
    let cut = check_program(
        &Symbol::new("blinky"),
        &[File {
            path: "blinky.qz",
            bytes: b"task {{{",
        }],
        &board,
        &db,
    );
    assert!(!codes(cut.expect_err("a broken source is refused")).is_empty());
}

#[test]
fn the_bumped_fact_records_are_the_frozen_ones() {
    // IC-QZ bump ~QN4FGE8: `ClockPlan.apply` is the list (N14-Q253), a sequence carries its settle
    // count (N14-Q253), a block's `divide` entry is a record (N14-Q254).
    let _: fn(ClockPlan) -> Vec<SeqRef> = |c| c.apply;
    let _: fn(SequenceFact) -> Option<u64> = |s| s.settle;
    let _: fn(DivideFact) -> (Symbol, Symbol, Symbol, Symbol, Vec<u64>) =
        |d| (d.block, d.param, d.reg, d.field, d.by);
    // IC-QZ bump ~G1W6MVX (N14-L416): `cache:` written or not, and a task statement that names a
    // board resource, kept for stage 3.
    let _: fn(Runtime) -> Option<Vec<Symbol>> = |r| r.cache;
    let _: fn(Symbol, Span) -> Stmt = |path, span| Stmt::BoardPath { path, span };
    // IC-QZ bump ~PBN2A1S (N14-Q293): the committed duty write and the ratio literal of a body value.
    let _: fn(u32, Rich, Symbol, Symbol, Span, Span) -> Stmt =
        |param, value, timer, event, at, span| Stmt::Duty {
            param,
            value,
            timer,
            event,
            at,
            span,
        };
    let _: fn(Exact) -> Rich = Rich::Ratio;
    // IC-QZ bump N14-L466 (additive): a `shared T` parameter and its `.write(..)` statement.
    let _: fn(Symbol) -> ParamTy = ParamTy::Shared;
    let _: fn(u32, Expr, Span) -> Stmt =
        |param, value, span| Stmt::SharedWrite { param, value, span };
    // IC-QZ bump N14-L467 (additive): the `lock` statement and a `shared` object read inside it.
    // IC-QZ bump N14-L468 (additive): the `budget <d>` of a `lock` is carried, in seconds.
    let _: fn(u32, Vec<Stmt>, Option<Exact>, Span) -> Stmt =
        |param, body, budget_s, span| Stmt::Lock {
            param,
            body,
            budget_s,
            span,
        };
    let _: fn(u32, quartzite_front::Ty) -> Expr = |param, ty| Expr::Shared { param, ty };
    // IC-QZ bump N14-L476 (additive): `a and b` on two `bool` operands.
    let _: fn(Box<Expr>, Box<Expr>) -> Expr = Expr::And;
    // IC-QZ bump N14-L477 (additive): `a or b` on two `bool` operands.
    let _: fn(Box<Expr>, Box<Expr>) -> Expr = Expr::Or;
    // IC-QZ bump N14-L472 (additive): `return;` ends the release.
    let _: fn(Span) -> Stmt = |span| Stmt::Return { span };
    // IC-QZ bump ~QNF1KGZ: a branch on a comparison of handle values, a quantity and a comparison.
    let _: fn(Rich, Vec<Stmt>, Vec<Stmt>, Span) -> Stmt = |cond, then, els, span| Stmt::Branch {
        cond,
        then,
        els,
        span,
    };
    // IC-QZ bump ~QNF1KGZ: `<handle>.<event> -> run ..` records its release.
    let _: fn(Run) -> Option<(Symbol, Symbol)> = |r| r.event;
    let _: fn(Exact, Symbol) -> Rich = |value, unit| Rich::Quantity { value, unit };
    let _: fn(Symbol, Rich, Rich) -> Rich = |op, l, r| Rich::Cmp {
        op,
        l: Box::new(l),
        r: Box::new(r),
    };

    // Behaviour: a record built by the frozen constructor is equal to itself and to nothing that
    // differs in its one field, and the facts carry the bumped records for the 170 MHz plan.
    let at = |line| Span {
        file: "blinky.qz".to_owned(),
        line,
        col: 1,
        end_line: line,
        end_col: 2,
    };
    let a = Stmt::BoardPath {
        path: Symbol::new("board.led"),
        span: at(3),
    };
    assert_eq!(
        a,
        Stmt::BoardPath {
            path: Symbol::new("board.led"),
            span: at(3)
        }
    );
    assert_ne!(
        a,
        Stmt::BoardPath {
            path: Symbol::new("board.other"),
            span: at(3)
        }
    );
    assert_eq!(
        Rich::Ratio(Exact::from_int(3)),
        Rich::Ratio(Exact::from_int(3))
    );
    assert_ne!(
        Rich::Ratio(Exact::from_int(3)),
        Rich::Ratio(Exact::from_int(4))
    );
    assert_eq!(
        ParamTy::Shared(Symbol::new("T")),
        ParamTy::Shared(Symbol::new("T"))
    );
    assert_ne!(
        ParamTy::Shared(Symbol::new("T")),
        ParamTy::Shared(Symbol::new("U"))
    );
}

/// The facts carry the bumped records for the 170 MHz plan; a clock no entry states is refused.
#[test]
fn the_clock_plan_of_the_g474_facts_is_derived_or_refused() {
    let db = facts();
    let plan = db
        .clock_plan(&Exact::from_int(170_000_000))
        .expect("a 170 MHz clock plan");
    assert_eq!(plan.sysclk_hz, Exact::from_int(170_000_000));
    assert!(
        !plan.apply.is_empty(),
        "the plan applies at least one sequence"
    );
    // Fail closed: a clock no entry states is refused with a diagnostic, never guessed.
    assert!(db.clock_plan(&Exact::from_int(7)).is_err());
}

#[test]
fn the_const_items_are_the_frozen_ones() {
    // IC-QZ bump ~GMDEY6P (additive): a `const` carries its evaluated value.
    let _: fn(ConstItem) -> (Symbol, Option<DeclTy>, Option<ConstVal>, Span) =
        |c| (c.name, c.ty, c.value, c.span);
    let _: fn(Exact, Symbol) -> ConstVal = |value, unit| ConstVal::Quantity { value, unit };
    let _: fn(i64) -> ConstVal = ConstVal::Int;
    let _: fn(Symbol) -> ConstVal = ConstVal::Variant;
    let _: fn(Symbol, Vec<(Option<Symbol>, ConstVal)>) -> ConstVal =
        |name, args| ConstVal::Call { name, args };
    let _: fn(ConstVal, ConstVal, bool) -> ConstVal = |lo, hi, inclusive| ConstVal::Range {
        lo: Box::new(lo),
        hi: Box::new(hi),
        inclusive,
    };
    let _: fn(Vec<ConstVal>) -> ConstVal = ConstVal::List;
    let _: fn(bool) -> ConstVal = ConstVal::Bool;
    // IC-QZ bump (N14-L449, additive): a `fixed<iN, frac: f>` constant, its mantissa and fraction bits.
    let _: fn(i64, u8) -> ConstVal = |mant, frac| ConstVal::Fixed { mant, frac };
    assert_eq!(ConstVal::Bool(true), ConstVal::Bool(true));
}

#[test]
fn the_fn_body_numbers_are_the_frozen_ones() {
    // IC-QZ bump N14-L448 (additive): a `fn` item carries its typed body summary.
    let _: fn(FnItem) -> Option<FnSummary> = |f| f.typed;
    let _: fn(FnSummary) -> (Vec<BodyField>, Vec<BodySite>, Vec<BodySite>) =
        |s| (s.fields, s.wide, s.sats);
    let _: fn(BodyField) -> (String, i128, i128, Ratio, Ratio, Option<BodyBound>) =
        |f| (f.name, f.lo, f.hi, f.scale, f.ferr, f.bound);
    let _: fn(BodyBound) -> (Ratio, Vec<(Symbol, Ratio)>) = |b| (b.c0, b.coefs);
    let _: fn(BodySite) -> (Span, String, i128, i128, u32) = |s| (s.at, s.text, s.lo, s.hi, s.bits);
    let _: fn(Ratio) -> (i128, i128) = |r| (r.num, r.den);
    assert_eq!(Ratio { num: 1, den: 2 }, Ratio { num: 1, den: 2 });
}

#[test]
fn the_claim_items_are_the_frozen_ones() {
    // IC-QZ bump ~DJ88BTH (quartzite 35, CANON K34): the `unmodelled` sets, `require`, `progress`
    // and `variant` items are read and carried; the root's `window` percentage is read.
    let _: fn(Root) -> Option<Exact> = |r| r.window;
    let _: fn(Items) -> Vec<UnmodelledSet> = |i| i.unmodelled;
    let _: fn(Items) -> Vec<Require> = |i| i.requires;
    let _: fn(Items) -> Vec<Progress> = |i| i.progress;
    let _: fn(Items) -> Vec<Variant> = |i| i.variants;
    // IC-QZ bump ~4JFPNC2: the items read and not built travel to the mid stage, which refuses them.
    let _: fn(Items) -> Vec<Refusal> = |i| i.unbuilt;
    let _: fn(UnmodelledSet) -> (Symbol, Option<Symbol>, Vec<Term>, Span) =
        |s| (s.name, s.owner, s.terms, s.span);
    let _: fn(Require) -> (Symbol, String, Option<String>, Option<String>, Vec<Symbol>) =
        |r| (r.name, r.pred, r.over, r.at, r.observe);
    let _: fn(Require) -> (Option<Symbol>, Option<String>, Option<String>, Span) =
        |r| (r.evidence, r.proved_by, r.proves, r.span);
    let _: fn(Progress) -> (Symbol, Symbol, Exact, Option<String>, Span) =
        |p| (p.name, p.observable, p.within_s, p.when, p.span);
    let _: fn(Variant) -> (Symbol, Option<Symbol>, Span) = |v| (v.name, v.eps, v.span);
    let _: fn(&Term) -> &Symbol = Term::name;
    let _: fn(Symbol, Vec<Symbol>, Span) -> Term =
        |name, path, span| Term::Cited { name, path, span };
    let _: [TermKind; 5] = [
        TermKind::Delay,
        TermKind::AddOut,
        TermKind::Gain,
        TermKind::Param,
        TermKind::Dyn,
    ];
    let _: [Band; 6] = [
        Band::Range(String::new(), String::new()),
        Band::Sym(String::new()),
        Band::Field(Vec::new()),
        Band::Expr(String::new()),
        Band::Derived,
        Band::Exact,
    ];
    let _: [TermSource; 3] = [
        TermSource::Text(String::new()),
        TermSource::Proof(String::new()),
        TermSource::Path(Vec::new()),
    ];
    let _: fn(Symbol) -> [Retire; 7] = |s| {
        [
            Retire::Proof,
            Retire::Sim,
            Retire::Twin,
            Retire::Bench(s.clone()),
            Retire::Identify(s.clone()),
            Retire::Premise(s),
            Retire::ClosedDerived,
        ]
    };
    assert_eq!(TermKind::Delay, TermKind::Delay);
}

#[test]
fn the_identity_facts_signatures_are_the_frozen_ones() {
    // IC-QZ additive bump ~RE99WPK (quartzite 16.2): the revision id, the silicon set, the settle.
    let _: for<'a> fn(&'a FactDb) -> Option<&'a quartzite_front::RevisionId> = FactDb::revision_id;
    let _: fn(&FactDb) -> &[Symbol] = FactDb::silicon_rev;
    let _: for<'a> fn(&'a FactDb) -> Option<&'a Exact> = FactDb::input_settle;
    let _: for<'a> fn(&'a Board) -> Option<&'a quartzite_front::Identity> = Board::identity;
    let _: for<'a> fn(&'a FactDb) -> Option<&'a Symbol> = FactDb::gpio_reset_mode;
    assert!(std::any::type_name_of_val(&FactDb::input_settle).ends_with("input_settle"));
}

#[test]
fn the_shared_item_is_the_frozen_one() {
    // IC-QZ bump ~8BBB3TS (additive): a `shared` carries its evaluated initial value.
    let _: fn(quartzite_front::SharedItem) -> (Symbol, DeclTy, Option<ConstVal>, Span) =
        |s| (s.name, s.ty, s.value, s.span);
    let s = quartzite_front::SharedItem {
        name: Symbol::new("refs"),
        ty: DeclTy::Scalar(quartzite_front::Ty::Bool),
        value: Some(ConstVal::Bool(false)),
        span: Span {
            file: String::new(),
            line: 1,
            col: 1,
            end_line: 1,
            end_col: 1,
        },
    };
    assert_eq!(s.value, Some(ConstVal::Bool(false)));
}

#[test]
fn the_fn_program_is_the_frozen_one() {
    // IC-QZ bump N14-L450 (additive): a typed `fn` summary carries its exact program.
    let _: fn(FnSummary) -> FnIr = |s| s.ir;
    let _: fn(FnIr) -> (Vec<FnNode>, Vec<IrParam>, Vec<u32>) = |i| (i.nodes, i.params, i.results);
    let _: fn(FnNode) -> (FnOp, i128, i128) = |n| (n.op, n.lo, n.hi);
    let _: fn(IrParam) -> (String, bool, i128, i128) = |p| (p.name, p.angle, p.lo, p.hi);
    let ir = FnIr {
        nodes: Vec::new(),
        params: Vec::new(),
        results: Vec::new(),
    };
    assert!(ir.nodes.is_empty() && ir.params.is_empty() && ir.results.is_empty());
}

#[test]
fn the_fn_ops_are_the_frozen_set() {
    let ops = [
        FnOp::Const(1),
        FnOp::Param(0),
        FnOp::Add(0, 1),
        FnOp::Sub(0, 1),
        FnOp::Neg(0),
        FnOp::Mul(0, 1),
        FnOp::RoundDiv {
            x: 0,
            by: 3,
            mode: FnRound::Round,
        },
        FnOp::Sat {
            x: 0,
            lo: -1,
            hi: 1,
        },
        FnOp::Max(0, 1),
        FnOp::Min(0, 1),
        FnOp::Sin(0),
        FnOp::Cos(0),
    ];
    assert_eq!(ops.len(), 12);
}

#[test]
fn the_fn_roundings_are_the_frozen_set() {
    let rounds = [
        FnRound::Floor,
        FnRound::Ceil,
        FnRound::Trunc,
        FnRound::Round,
        FnRound::RoundEven,
    ];
    assert_eq!(rounds.len(), 5);
}

#[test]
fn the_test_name_check_signatures_are_the_frozen_ones() {
    // Additive to IC-QZ (decision N14-L469): the name check of a member's test sources and
    // the two readers of a board it needs.
    let _: fn(&[File<'_>], &Checked, &Board, &FactDb) -> Vec<Diagnostic> = check_test_names;
    let _: fn(&Board, &Symbol) -> bool = Board::has_name;
    let _: fn(&Board) -> Vec<Symbol> = Board::names;
    assert!(std::any::type_name_of_val(&check_test_names).ends_with("check_test_names"));
}

#[test]
fn the_test_plan_signature_is_the_frozen_one() {
    use quartzite_front::{SkipKind, TestRow, read_tests};
    // Additive to IC-QZ (decision N14-L474): the reader of the `test` items of a member's test
    // sources, for the `qz test` runner.
    let _: fn(&[File<'_>]) -> Vec<TestRow> = read_tests;
    let _ = [SkipKind::No, SkipKind::Waived, SkipKind::Unwaived];
    let _ = |r: TestRow| {
        let TestRow {
            file: _,
            line: _,
            col: _,
            name: _,
            levels: _,
            skip: _,
            fixture: _,
            expects: _,
            uses: _,
        } = r;
    };
    assert!(std::any::type_name_of_val(&read_tests).ends_with("read_tests"));
}

#[test]
fn the_serial_port_takes_are_the_frozen_ones() {
    use quartzite_front::{LetValue, UartParity, UsartTake};
    // IC-QZ bump ~WFBPH7Q (additive): `LetValue::Usart` and its types, a serial port claim (19.1).
    let _: fn(UsartTake) -> LetValue = LetValue::Usart;
    let _ = [UartParity::None, UartParity::Even, UartParity::Odd];
    let _ = |u: UsartTake| {
        let UsartTake {
            peripheral: _,
            baud: _,
            actual_baud: _,
            brr: _,
            data_bits: _,
            parity: _,
            stop_bits: _,
            tx_queue: _,
            tx: _,
            rx: _,
        } = u;
    };
    assert!(std::any::type_name::<UsartTake>().ends_with("UsartTake"));
    assert_ne!(UartParity::Even, UartParity::Odd);
}

#[test]
fn the_i2c_take_is_the_frozen_one() {
    use quartzite_front::{I2cBus, I2cTake, LetValue, TimingFact};
    // IC-QZ bump ~CSTMY1B (additive): `LetValue::I2c`, `I2cTake`, `TimingFact` and `I2cBus`: an I2C master claim
    // by a chip-data `timingr` table row (19.1, N14-L471 follow-up).
    let _: fn(I2cTake) -> LetValue = LetValue::I2c;
    let _ = |t: I2cTake| {
        let I2cTake {
            peripheral: _,
            speed_hz: _,
            kernel_hz: _,
            row: _,
            timingr: _,
            rise: _,
            fall: _,
            anfoff: _,
            dnf: _,
        } = t;
    };
    let _ = |t: TimingFact| {
        let TimingFact {
            block: _,
            name: _,
            kernel_hz: _,
            speed_hz: _,
            word: _,
            rise: _,
            fall: _,
            anfoff: _,
            dnf: _,
        } = t;
    };
    let _ = |b: I2cBus| {
        let I2cBus {
            name: _,
            rise: _,
            fall: _,
        } = b;
    };
    assert!(std::any::type_name::<I2cTake>().ends_with("I2cTake"));
    // This match lists every variant: adding one must touch this test.
    let name = |v: &LetValue| match v {
        LetValue::ResetCause => "reset_cause",
        LetValue::PwmTimer(_) => "pwm_timer",
        LetValue::PwmChannel(_) => "pwm_channel",
        LetValue::Pwm3(_) => "pwm3",
        LetValue::AdcTake(_) => "adc_take",
        LetValue::Sense(_) => "sense",
        LetValue::Count(_) => "count",
        LetValue::Usart(_) => "usart",
        LetValue::Spi(_) => "spi",
        LetValue::I2c(_) => "i2c",
    };
    assert_eq!(name(&LetValue::ResetCause), "reset_cause");
}

#[test]
fn the_spi_take_is_the_frozen_one() {
    use quartzite_front::{LetValue, SpiBus, SpiTake};
    // IC-QZ bump ~HZSHR1W (additive): `LetValue::Spi` and `SpiTake`, a spi master claim: the clock gate (19.1).
    // IC-QZ bump ~AQ7RZCQ (additive): `SpiTake::bus` and `SpiBus`, the bus clocking of `claim(sck:, max:)`.
    let _: fn(SpiTake) -> LetValue = LetValue::Spi;
    let _ = |s: SpiTake| {
        let SpiTake { peripheral: _, bus } = s;
        let _: Option<SpiBus> = bus;
    };
    let _ = |b: SpiBus| {
        let SpiBus {
            requested: _,
            max: _,
            div: _,
            field: _,
            achieved_hi: _,
            achieved_lo: _,
            cfg_steps: _,
        } = b;
    };
    assert!(std::any::type_name::<SpiTake>().ends_with("SpiTake"));
    assert!(std::any::type_name::<SpiBus>().ends_with("SpiBus"));
}

/// A `u32` task `state` is a `Ty::Num` over 0..=4294967295 (N14-L484): no new IC-QZ type, so `Num`
/// keeps `i64` bounds wide enough for it.
#[test]
fn a_u32_is_a_num_over_the_unsigned_32_bit_range() {
    use quartzite_front::{Num, Ty};
    let u32_ty = Ty::Num(Num {
        lo: 0,
        hi: i64::from(u32::MAX),
        frac: 0,
        dec: 0,
    });
    let Ty::Num(n) = u32_ty else { unreachable!() };
    assert_eq!((n.lo, n.hi, n.frac, n.dec), (0, 4_294_967_295, 0, 0));
}

/// `Num.dec` (IC-QZ bump ~M1VJFXW, additive): the decimal scale exponent, value = m * 2^-frac * 10^-dec.
/// `pct<u16>` is `dec` 4 (100% = 10000 counts, N14-L491); every older type has `dec` 0.
#[test]
fn a_num_holds_a_decimal_scale_beside_the_binary_one() {
    use quartzite_front::Num;
    let pct = Num {
        lo: 0,
        hi: 65535,
        frac: 0,
        dec: 4,
    };
    assert_eq!((pct.frac, pct.dec), (0, 4));
    assert_ne!(pct, Num { dec: 0, ..pct });
}

/// `Expr::CmpU` (IC-QZ bump N14-L485, additive): a comparison of two words read as unsigned.
#[test]
fn a_cmpu_expression_holds_an_operator_and_two_operands() {
    use quartzite_front::{CmpOp, Expr};
    let _: fn(CmpOp, Box<Expr>, Box<Expr>) -> Expr = Expr::CmpU;
    let e = Expr::CmpU(
        CmpOp::Lt,
        Box::new(Expr::Const(1)),
        Box::new(Expr::Const(2)),
    );
    assert!(matches!(e, Expr::CmpU(CmpOp::Lt, ..)));
}

/// The headers of std (~HTV6ZGQ, additive): one table holds what each operation takes, what it
/// gives, the states of its receiver and whether it waits.
#[test]
fn the_headers_of_std_stand_in_one_table() {
    use quartzite_front::ops::{OpHeader, Recv, STD_OPS, find};
    let _: for<'a> fn(Recv, &'a str) -> Option<&'static OpHeader> = find;
    for name in ["set", "pressed", "read", "get", "duty", "split", "print"] {
        assert!(
            STD_OPS.iter().any(|o| o.name == name),
            "`{name}` has no row"
        );
    }
}

#[test]
fn a_pin_is_set_with_a_bool_and_an_input_pin_is_never_set() {
    use quartzite_front::ops::{Recv, find};
    let set = find(Recv::PinOutput, "set").expect("set on Pin[Output]");
    assert_eq!((set.args, set.result), (&["bool"][..], "void"));
    assert!(find(Recv::PinInput, "set").is_none());
}

#[test]
fn an_input_pin_is_pressed_for_a_bool() {
    use quartzite_front::ops::{Recv, find};
    let pressed = find(Recv::PinInput, "pressed").expect("pressed on Pin[Input]");
    assert_eq!((pressed.args.len(), pressed.result), (0, "bool"));
}

#[test]
fn both_pwm_faces_take_a_duty() {
    use quartzite_front::ops::{Recv, find};
    assert!(find(Recv::Pwm, "duty").is_some() && find(Recv::Saturating, "duty").is_some());
}

#[test]
fn a_serial_port_splits_into_its_two_halves() {
    use quartzite_front::ops::{Recv, find};
    assert_eq!(find(Recv::Uart, "split").expect("split").result, "(Tx, Rx)");
}

#[test]
fn a_header_marks_the_calls_that_wait() {
    use quartzite_front::ops::{Recv, find};
    assert!(find(Recv::Sensor, "read").expect("read on Sensor").waits);
    assert!(!find(Recv::Shared, "read").expect("read on shared").waits);
    assert!(!find(Recv::Latest, "get").expect("get on Latest").waits);
    assert!(find(Recv::Tx, "print").expect("print on Tx").waits);
}

#[test]
fn every_header_is_unique_on_its_receiver_and_names_a_state() {
    use quartzite_front::ops::{Recv, STD_OPS, rows_of};
    for o in STD_OPS {
        let same = STD_OPS
            .iter()
            .filter(|p| p.recv == o.recv && p.name == o.name)
            .count();
        assert_eq!(same, 1);
        assert!(!o.states.is_empty(), "`{}` names no state", o.name);
    }
    let names: Vec<&str> = rows_of(Recv::Sensor).map(|o| o.name).collect();
    assert_eq!(names, ["read"]);
}
