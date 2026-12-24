//! `fmt` over the Release 2 grammar slice (decision rows R2-02, R2-03, R2-05, R2-07, R2-13):
//! the state bracket `T[S]`, the arrow `[S -> T]`, the exits `, on E -> U`, the revision glue
//! `Dev@2[Open]`, `static`, `Pin[Input]`. Every construct round-trips (parse, format, parse
//! gives one tree and the same findings) and formats idempotently. Spacing inside a state
//! bracket is kept as the writer left it, one space where trivia stood (lithos 3.2), so the
//! tests pin that too.

use regolith_syntax::{Element, Node, Product, fmt, parse};

fn q(src: &str) -> String {
    fmt(src, Some(Product::Quartzite))
}

/// The tree without trivia and spans: node kinds and significant token texts, in order.
fn shape(src: &str) -> String {
    let p = parse(src, Some(Product::Quartzite));
    let mut parts: Vec<String> = Vec::new();
    walk(src, &p.cst, &mut parts);
    for d in &p.diagnostics {
        parts.push(format!("\n{} {}", d.code, d.slug));
    }
    parts.concat()
}

fn walk(src: &str, n: &Node, parts: &mut Vec<String>) {
    parts.push(format!("({:?}", n.kind));
    for c in &n.children {
        match c {
            Element::Node(k) => walk(src, k, parts),
            Element::Token(t) if t.kind.is_trivia() => {}
            Element::Token(t) => parts.push(format!(" {:?}", t.text(src))),
        }
    }
    parts.push(")".to_owned());
}

/// Format once and twice, then compare the trees.
fn check_round_trip(src: &str) {
    let once = q(src);
    assert_eq!(q(&once), once, "not idempotent: {src:?}");
    assert_eq!(
        shape(&once),
        shape(src),
        "tree changed: {src:?} -> {once:?}"
    );
}

fn check_all(cases: &[&str]) {
    for c in cases {
        check_round_trip(c);
    }
}

fn check_kept(cases: &[&str]) {
    for c in cases {
        assert_eq!(q(c), *c, "{c}");
        check_round_trip(c);
    }
}

const ARROWS: &[&str] = &[
    "fn f(v: &mut Valve[Closed -> Open]) -> void {}\n",
    "fn f(v: &mut Valve[Closed->Open]) -> void {}\n",
    "fn f(v: &mut Valve[A | B -> C | D]) -> void {}\n",
    "fn f(v: &mut Valve[A|B->C|D]) -> void {}\n",
    "fn f(v: &mut Valve[Closed]) -> void {}\n",
    "fn f(v: Valve[Closed | Open]) -> void {}\n",
];

const EXITS: &[&str] = &[
    "fn f(v: &mut Valve[Opening -> Open, on Stuck -> Fault]) -> void {}\n",
    "fn f(v: &mut Valve[Opening -> Open, on Stuck -> Fault, on Timeout -> Idle]) -> void {}\n",
    "fn f(v: &mut Valve[Opening -> Open, on Stuck | Jammed -> Fault]) -> void {}\n",
    "fn f(v: &mut Valve[Opening -> Open, on .stuck -> Fault | Idle]) -> void {}\n",
    "fn f(v: &mut Valve[Opening -> Open, on Stuck -> Fault,]) -> void {}\n",
    "fn f(v: &mut Valve[Opening->Open,on Stuck->Fault]) -> void {}\n",
    "fn f(v: &mut Valve[Opening -> Open, on cancelled -> Fault]) -> void {}\n",
];

const STATE_WORDS: &[&str] = &[
    "fn shut(v: &mut Valve[_ -> Closed]) -> void {}\n",
    "fn f(v: &mut Valve[Closed -> Open, on error -> _]) -> void {}\n",
    "fn f(v: &mut Valve[Closed | Open -> Open, on error | cancelled -> same]) -> void {}\n",
    "fn f(v: &mut Valve[_ -> same]) -> void {}\n",
    "fn f(v: &mut Valve[_]) -> void {}\n",
    "fn f(v: &mut Valve[_ -> _]) -> void {}\n",
];

/// Refused at stage 1 (check 16 and X9); the formatter still keeps tree and findings.
const REFUSED: &[&str] = &[
    "fn f(v: &mut Valve[Locked, on ProgramFailed -> Unlocked]) -> void {}\n",
    "fn f(v: &mut Valve [Closed]) -> void {}\n",
    "fn f(v: &mut Valve[Closed -> Open -> Idle]) -> void {}\n",
    "fn f(v: &mut Valve[closed -> Open]) -> void {}\n",
    "let d: Dev @2[Open] = x;\n",
];

const GENERIC: &[&str] = &[
    "let t: Transfer<T>[Running] = x;\n",
    "let t: Dma<u8, 4>[CpuOwned -> DeviceOwned] = x;\n",
    "let t: Dma[CpuOwned] = x;\n",
    "fn f(d: &mut Dma[CpuOwned -> DeviceOwned]) -> void {}\n",
    "let t: Foo<[4]u8>[Idle] = x;\n",
    "let t: []Valve[Open] = x;\n",
    "let t: [4]Valve[Open -> Closed] = x;\n",
    "let t: ?Valve[Open] = x;\n",
    "fn f(v: &mut ?Valve[Open -> Closed, on Stuck -> Fault]) -> void {}\n",
    "let t: Outer<Inner<u8>[A]>[B -> C] = x;\n",
];

const ARRAY_VS_STATE: &[&str] = &[
    "let a: Foo[N] = x;\n",
    "let a = Foo[N];\n",
    "let a = foo[N];\n",
    "let a = foo[N][M];\n",
    "let a: [N]u8 = x;\n",
    "let a: Foo<u8>[N] = x;\n",
    "let a = x[Hi:Lo];\n",
    "let a = 5[mA];\n",
    "let a: Foo[64] = x;\n",
];

const REVISIONS: &[&str] = &[
    "let d: Dev@2[Open] = x;\n",
    "let d: Dev@2[Open -> Closed] = x;\n",
    "let d: Dev@12[A | B] = x;\n",
    "let d = x @ 2[V];\n",
    "let d: Dev@2<u8>[Open] = x;\n",
];

const STATICS: &[&str] = &[
    "static x: u8;\n",
    "static x: u8 sat = 0;\n",
    "static phase: wrapping u27 = 0;\n",
    "static st: Valve[Closed] = x;\n",
    "static st: Valve[Closed -> Open];\n",
    "task t() {\n    static n: u8 = 0;\n    static v: Valve[Idle];\n}\n",
];

const PINS: &[&str] = &[
    "task blink(led: Pin<PA5>[Output]) { }\n",
    "task blink(led: Pin<PA5>[Input]) { }\n",
    "task blink(led: Pin[Output]) { }\n",
    "task blink(led: Pin[Input]) { }\n",
    "task blink(led: Pin[Input], b: &mut Pin<PB5>[Output]) { }\n",
    "let p: Pin<PB5>[Output] = board.pb5.output(initial: .low);\n",
    "let p: Pin<PB5>[Input] = board.pb5.input();\n",
];

const COMMENTS: &[&str] = &[
    "fn f(v: &mut Valve[Closed -> Open]) -> void {} // c\n",
    "fn f(v: &mut Valve[Closed -> // c\n    Open]) -> void {}\n",
    "fn f(v: &mut Valve[Closed // c\n    -> Open]) -> void {}\n",
    "fn f(\n    v: &mut Valve[Closed -> Open], // c\n    w: &mut Valve[A -> B, on E -> C], // d\n) -> void {}\n",
    "fn f(v: &mut Valve[Opening -> Open,\n    on Stuck -> Fault, // c\n    on Timeout -> Idle]) -> void {}\n",
    "fn f(v: &mut Valve[S -> S // c\n]) -> void {}\n",
    "// c\nstatic st: Valve[Closed]; // d\n",
];

#[test]
fn arrows_round_trip() {
    check_all(ARROWS);
}

#[test]
fn state_words_round_trip_and_stay_clean() {
    check_all(STATE_WORDS);
    check_kept(STATE_WORDS);
    for c in STATE_WORDS {
        assert!(!shape(c).contains("R10201"), "{c}");
    }
}

#[test]
fn exits_round_trip() {
    check_all(EXITS);
}

#[test]
fn refused_brackets_round_trip_with_their_findings() {
    check_all(REFUSED);
    assert!(shape(REFUSED[0]).contains("R10201 syntax_unexpected"));
}

#[test]
fn generic_and_nested_brackets_round_trip() {
    check_all(GENERIC);
    check_kept(GENERIC);
}

#[test]
fn array_bracket_and_state_bracket_stay_apart() {
    check_kept(ARRAY_VS_STATE);
}

#[test]
fn revision_glue_round_trips() {
    check_kept(REVISIONS);
}

#[test]
fn static_round_trips() {
    check_kept(STATICS);
}

#[test]
fn pin_states_round_trip() {
    check_kept(PINS);
}

#[test]
fn comments_beside_arrows_round_trip() {
    check_kept(COMMENTS);
}

#[test]
fn spacing_in_a_state_bracket_is_canonical() {
    for (src, want) in [
        (
            "fn f(v: &mut Valve[A   ->   B  ,  on  E  ->  C]) -> void {}\n",
            "fn f(v: &mut Valve[A -> B, on E -> C]) -> void {}\n",
        ),
        ("let v: Valve[A->B] = x;\n", "let v: Valve[A -> B] = x;\n"),
        (
            "let v: Valve[ A -> B ] = x;\n",
            "let v: Valve[A -> B] = x;\n",
        ),
        (
            "let v: Valve[A|B->C] = x;\n",
            "let v: Valve[A | B -> C] = x;\n",
        ),
        (
            "let v: Valve[S->T,on E->U] = x;\n",
            "let v: Valve[S -> T, on E -> U] = x;\n",
        ),
        (
            "let v: Valve[ Closed ] = x;\n",
            "let v: Valve[Closed] = x;\n",
        ),
        ("let v: Dev@2[A->B] = x;\n", "let v: Dev@2[A -> B] = x;\n"),
        ("let v: Foo<u8>[A|B] = x;\n", "let v: Foo<u8>[A | B] = x;\n"),
        // not collapsed
        (
            "let v: V[A|B->A|B] = x;\n",
            "let v: V[A | B -> A | B] = x;\n",
        ),
    ] {
        assert_eq!(q(src), want, "{src}");
        assert_eq!(q(want), want, "{want}");
        assert_eq!(shape(want), shape(&q(src)), "{src}");
    }
}

#[test]
fn canonical_state_brackets_are_kept_and_other_brackets_are_untouched() {
    check_kept(&[
        "let v: Valve[S -> T, on E -> U] = x;\n",
        "let v: Valve[A | B -> C] = x;\n",
        "let v: V[A | B -> A | B] = x;\n",
        "let v: Valve[Closed] = x;\n",
        "let a = foo[ i ];\n",
        "let a = x[Hi:Lo];\n",
        "let a = 5[mA];\n",
    ]);
}

#[test]
fn same_state_arrow_collapses_everywhere_it_is_a_state_bracket() {
    for (src, want) in [
        (
            "let d: Dev@2[Open -> Open] = x;\n",
            "let d: Dev@2[Open] = x;\n",
        ),
        ("let t: Foo<u8>[A -> A] = x;\n", "let t: Foo<u8>[A] = x;\n"),
        ("let t: [4]Valve[A->A] = x;\n", "let t: [4]Valve[A] = x;\n"),
        ("static s: Valve[A -> A];\n", "static s: Valve[A];\n"),
        (
            "let t: Dma[CpuOwned -> CpuOwned] = x;\n",
            "let t: Dma[CpuOwned] = x;\n",
        ),
    ] {
        assert_eq!(q(src), want, "{src}");
        assert_eq!(q(want), want);
        assert_eq!(shape(want), shape(&q(src)));
    }
}

#[test]
fn same_state_arrow_with_an_exit_or_a_set_or_a_comment_is_kept() {
    check_kept(&[
        "let t: V[A -> A, on E -> B] = x;\n",
        "let t: V[A | B -> A | B] = x;\n",
        "let t: V[A -> B | A] = x;\n",
        "let t: V[A -> a] = x;\n",
    ]);
}
