//! A `return` out of a `lock` restores the interrupt mask first (21.1 Masked region, N14-L468):
//! every `ret` of a task with a masked region is behind the `mask_restore` of each region open
//! at it, and the verifier (LV15) refuses a unit with a path from `mask_raise` to `ret` or `trap`
//! that skips the restore.
//!
//! The task is `task blink(led: Pin[Output], n: shared u8) { lock n budget 5us { .. return; .. } }`
//! in the forms `return;`, `.. orelse return;` (`let rf = r.get() orelse return;`), alone and
//! inside an `if`. A `catch return` has no form in the front end yet: the shared exit helper
//! (`FnBuilder::ret_from_regions`) is the one place such a form must call.

use std::collections::{BTreeMap, BTreeSet};

use quartzite_front::{CmpOp, Expr, Num, Param, ParamTy, Rich, RichTy, Stmt, Task, Ty};
use quartzite_lir::{
    AddressMap, DataKind, Extent, Init, InterpRun, LirData, LirMemory, LirSpace, LirUnit, Op,
    Place, RamMode, ScriptWorld, Symbol, Terminator, TraceEnd, TraceEvent, interpret_in,
    verify_all, verify_unit,
};
use quartzite_mid::body::{
    BodyInput, Cost, LatestBind, Raise, body_symbol, entry_symbol, task_unit,
};
use regolith_diag::Span;

fn sym(s: &str) -> Symbol {
    Symbol::new(s)
}

fn span(col: u32) -> Span {
    Span {
        file: "lock_exits.qz".to_owned(),
        line: 3,
        col,
        end_line: 3,
        end_col: col + 8,
    }
}

fn u8t() -> Ty {
    Ty::Num(Num {
        lo: 0,
        hi: 255,
        frac: 0,
        dec: 0,
    })
}

fn shared() -> Expr {
    Expr::Shared {
        param: 0,
        ty: u8t(),
    }
}

fn write(v: i64, col: u32) -> Stmt {
    Stmt::SharedWrite {
        param: 0,
        value: Expr::Const(v),
        span: span(col),
    }
}

fn ret(col: u32) -> Stmt {
    Stmt::Return { span: span(col) }
}

fn lock(body: Vec<Stmt>) -> Stmt {
    Stmt::Lock {
        param: 0,
        body,
        budget_s: None,
        span: span(1),
    }
}

/// `if v < 100 { n = 0; return; }` then `n = 1`, the shared read in the condition.
fn if_return() -> Vec<Stmt> {
    vec![
        Stmt::If {
            cond: Expr::Cmp(CmpOp::Lt, Box::new(shared()), Box::new(Expr::Const(100))),
            then: vec![write(0, 20), ret(30)],
            els: Vec::new(),
            span: span(10),
        },
        write(1, 40),
    ]
}

/// `let rf = r.get() orelse return;` after a write: `r` is the `Latest` parameter 1.
fn orelse_return() -> Vec<Stmt> {
    vec![
        write(0, 20),
        Stmt::Bind {
            name: sym("rf"),
            ty: RichTy::Value,
            value: Rich::OrReturn(Box::new(Rich::Get { param: 1 })),
            span: span(30),
        },
        write(1, 40),
    ]
}

fn plain_return() -> Vec<Stmt> {
    vec![write(0, 20), ret(30), write(1, 40)]
}

fn in_if(inner: Stmt) -> Vec<Stmt> {
    vec![Stmt::If {
        cond: Expr::Bool(true),
        then: vec![inner],
        els: Vec::new(),
        span: span(5),
    }]
}

fn task(body: Vec<Stmt>) -> Task {
    Task {
        name: sym("blink"),
        params: vec![
            Param {
                name: sym("n"),
                ty: ParamTy::Shared(sym("u8")),
                span: span(12),
            },
            Param {
                name: sym("r"),
                ty: ParamTy::Latest(sym("Ref")),
                span: span(14),
            },
        ],
        aggregates: Vec::new(),
        states: Vec::new(),
        locals: Vec::new(),
        body,
        span: span(1),
    }
}

fn binds() -> Vec<LatestBind> {
    let b = |param, name: &str, bytes| LatestBind {
        param,
        object: sym(name),
        sym: sym(&format!("@rt.shared.{name}")),
        bytes,
        fields: Vec::new(),
        preempted: true,
        raise: Raise::Basepri(32),
        cost: Cost::none(),
    };
    vec![b(0, "ntasks", 1), b(1, "refs", 1)]
}

fn lower(body: Vec<Stmt>) -> LirUnit {
    let (unit, space) = (sym("ctx.blink"), sym("data"));
    task_unit(&BodyInput {
        unit: &unit,
        task: &task(body),
        outputs: &[],
        pwms: &[],
        sensors: &[],
        fns: &[],
        counts: &[],
        latest_binds: &binds(),
        consts: &[],
        space: (&space, 32),
        period_s: None,
    })
    .expect("the task lowers")
}

/// The unit `rt.shared`: the two objects, zeroed.
fn rt_shared() -> LirUnit {
    let item = |name: &str| LirData {
        sym: sym(&format!("@rt.shared.{name}")),
        space: sym("data"),
        kind: DataKind::Bss,
        place: Place::Default,
        vectors: false,
        align: 1,
        init: vec![Init::Zero(1)],
    };
    LirUnit {
        name: sym("rt.shared"),
        context: sym("rt.shared"),
        spaces: vec![LirSpace {
            name: sym("data"),
            bits: 32,
            stack: false,
        }],
        data: vec![item("ntasks"), item("refs")],
        fns: Vec::new(),
        bounds: Vec::new(),
        ranges: Vec::new(),
        windows: Vec::new(),
        spans: Vec::new(),
    }
}

/// Every path from the entry of each function: no `ret` or `trap` with a raise still open.
fn open_at_exit(u: &LirUnit) -> Vec<(u32, u32)> {
    let mut bad = Vec::new();
    for f in &u.fns {
        let index: BTreeMap<u32, usize> = f
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| (b.id, i))
            .collect();
        let mut seen: BTreeSet<(usize, u32)> = BTreeSet::new();
        let mut work = vec![(0usize, 0u32)];
        while let Some((bi, mut depth)) = work.pop() {
            if !seen.insert((bi, depth)) {
                continue;
            }
            let b = &f.blocks[bi];
            for i in &b.instrs {
                match i.op {
                    Op::MaskRaise(_) => depth += 1,
                    Op::MaskRestore(_) => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
            match &b.term {
                Terminator::Ret(_) | Terminator::Trap(_) => {
                    if depth > 0 {
                        bad.push((b.id, depth));
                    }
                }
                Terminator::Jump(t) => work.push((index[&t.block], depth)),
                Terminator::Br {
                    then, otherwise, ..
                } => {
                    work.push((index[&then.block], depth));
                    work.push((index[&otherwise.block], depth));
                }
            }
        }
    }
    bad
}

fn cases() -> Vec<(&'static str, Vec<Stmt>)> {
    vec![
        ("return", vec![lock(plain_return())]),
        ("return in if", vec![lock(if_return())]),
        ("orelse return", vec![lock(orelse_return())]),
        ("return, lock in if", in_if(lock(plain_return()))),
        ("return in if, lock in if", in_if(lock(if_return()))),
        ("orelse return, lock in if", in_if(lock(orelse_return()))),
        (
            "nested locks, inner return",
            vec![lock(vec![write(2, 5), lock(plain_return()), write(3, 6)])],
        ),
    ]
}

#[test]
fn every_ret_is_behind_the_restore_of_each_open_region() {
    for (name, body) in cases() {
        let u = lower(body);
        assert!(
            u.fns
                .iter()
                .flat_map(|f| &f.blocks)
                .any(|b| b.instrs.iter().any(|i| matches!(i.op, Op::MaskRaise(_)))),
            "{name}: the lock must be a masked region"
        );
        assert_eq!(
            open_at_exit(&u),
            Vec::new(),
            "{name}: ret with the mask raised"
        );
    }
}

#[test]
fn the_verifier_accepts_the_lowered_units() {
    for (name, body) in cases() {
        let refused = verify_unit(&lower(body));
        assert!(
            refused.iter().all(|r| format!("{:?}", r.rule) == "LV13"),
            "{name}: {refused:?}"
        );
    }
}

#[test]
fn the_verifier_refuses_a_ret_with_the_mask_raised_naming_the_block() {
    let mut u = lower(vec![lock(if_return())]);
    // the `return` arm is the first block that restores and returns: drop its restore
    let f = body_fn(&mut u);
    let (bi, id) = f
        .blocks
        .iter()
        .enumerate()
        .find(|(_, b)| {
            matches!(b.term, Terminator::Ret(_))
                && b.instrs.iter().any(|i| matches!(i.op, Op::MaskRestore(_)))
        })
        .map(|(i, b)| (i, b.id))
        .expect("a block restores and returns");
    let b = &mut f.blocks[bi];
    let keep: Vec<bool> = b
        .instrs
        .iter()
        .map(|i| !matches!(i.op, Op::MaskRestore(_)))
        .collect();
    let mut k = keep.iter();
    b.instrs.retain(|_| *k.next().unwrap_or(&true));
    // spans stay one per instruction: the unit's span table is keyed by line, so only the
    // rule is compared here
    let refused = verify_unit(&u);
    let lv15: Vec<_> = refused
        .iter()
        .filter(|r| format!("{:?}", r.rule) == "LV15")
        .collect();
    assert!(!lv15.is_empty(), "no LV15 refusal: {refused:?}");
    assert!(
        lv15.iter().any(|r| r.detail.contains(&format!("b{id}"))),
        "the refusal names b{id}: {lv15:?}"
    );
}

#[test]
fn the_verifier_refuses_a_unit_whose_restore_is_missing() {
    let mut u = lower(vec![lock(vec![write(0, 20), write(1, 40)])]);
    for b in &mut body_fn(&mut u).blocks {
        b.instrs.retain(|i| !matches!(i.op, Op::MaskRestore(_)));
    }
    let refused = verify_unit(&u);
    assert!(
        refused
            .iter()
            .any(|r| format!("{:?}", r.rule) == "LV15" && r.detail.contains("ret")),
        "{refused:?}"
    );
}

/// The function that holds the masked region.
fn body_fn(u: &mut LirUnit) -> &mut quartzite_lir::LirFn {
    u.fns
        .iter_mut()
        .find(|f| {
            f.blocks
                .iter()
                .any(|b| b.instrs.iter().any(|i| matches!(i.op, Op::MaskRaise(_))))
        })
        .expect("a function with a masked region")
}

fn run(u: LirUnit) -> quartzite_lir::LirTrace {
    let units = [u, rt_shared()];
    let build = verify_all(&units, &[]).unwrap_or_else(|r| panic!("refused: {r:?}"));
    let unit = sym("ctx.blink");
    let mut symbols = BTreeMap::new();
    symbols.insert(entry_symbol(&unit), 0x0800_0101);
    symbols.insert(body_symbol(&unit), 0x0800_0201);
    symbols.insert(sym("@rt.shared.ntasks"), 0x2000_0100);
    symbols.insert(sym("@rt.shared.refs"), 0x2000_0104);
    let map = AddressMap {
        symbols,
        stack: Extent {
            lo: 0x2000_7000,
            hi: 0x2000_8000,
            load: None,
        },
        extents: BTreeMap::new(),
    };
    let mut mem = LirMemory::new(&build, &map, RamMode::Initialised);
    let entry = entry_symbol(&unit);
    let r = InterpRun {
        build: &build,
        entry: &entry,
        args: &[],
        map: &map,
        ram: RamMode::Initialised,
        step_limit: 1000,
    };
    let mut world = ScriptWorld::new(Vec::new(), Vec::new());
    interpret_in(&r, &mut mem, &mut world).expect("the entry run runs")
}

#[test]
fn the_mask_after_each_release_is_the_mask_before_the_raise() {
    for (name, body) in cases() {
        let t = run(lower(body));
        assert_eq!(t.end, TraceEnd::Ret(None), "{name}: {t:?}");
        let mut depth = 0i32;
        for e in &t.events {
            match e {
                TraceEvent::MaskRaise { .. } => depth += 1,
                TraceEvent::MaskRestore => depth -= 1,
                _ => {}
            }
            assert!(depth >= 0, "{name}: a restore with nothing raised: {t:?}");
        }
        assert_eq!(depth, 0, "{name}: the run ends with the mask raised: {t:?}");
    }
}

#[test]
fn the_return_exit_is_taken_in_the_run() {
    // `v < 100` holds for the zeroed object: the `return` arm runs, so the run restores before
    // its `ret` and never reaches the write after the `if`
    let t = run(lower(vec![lock(if_return())]));
    let raises = t
        .events
        .iter()
        .filter(|e| matches!(e, TraceEvent::MaskRaise { .. }))
        .count();
    let restores = t
        .events
        .iter()
        .filter(|e| matches!(e, TraceEvent::MaskRestore))
        .count();
    assert_eq!((raises, restores), (1, 1), "{t:?}");
}
