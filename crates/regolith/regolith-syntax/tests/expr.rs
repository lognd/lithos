//! Expressions and precedence (grammar.ebnf.md, the `peg` block part 4, rule X7) and the stage-1 refusals of
//! `R101xx` / `R102xx`: one `<code>_<slug>__refuse` and one `__accept` test per code the parser
//! emits (unit exit of decision N14-L214), each refuse test pinned to its `line:col`.

#![allow(non_snake_case)]

use std::str::FromStr;

use regolith_diag::{Code, Registry};
use regolith_syntax::{LineIndex, Product, SYNTAX_CODES, parse, parse_expression};

const QZ: Option<Product> = Some(Product::Quartzite);
const GLN: Option<Product> = Some(Product::Galena);

fn tree(src: &str) -> String {
    let (e, d) = parse_expression(src, QZ);
    assert!(d.is_empty(), "{src}: {d:?}");
    e.expect("an expression").sexpr(src)
}

/// The first diagnostic of `src` is `code` at `line:col`.
fn refuse(src: &str, p: Option<Product>, code: &str, line: u32, col: u32) {
    let r = parse(src, p);
    assert_eq!(r.cst.print(src), src);
    let d = r
        .diagnostics
        .first()
        .unwrap_or_else(|| panic!("{src}: parses"));
    let at = LineIndex::new(src).line_col(d.span.start);
    assert_eq!(
        (d.code, at.line, at.col),
        (code, line, col),
        "{src}: {}",
        d.render(&LineIndex::new(src))
    );
}

fn accept(src: &str, p: Option<Product>) {
    let r = parse(src, p);
    assert_eq!(r.cst.print(src), src);
    assert!(r.diagnostics.is_empty(), "{src}: {:?}", r.diagnostics);
}

#[test]
fn syntax_codes_are_registered_with_their_slugs() {
    let reg = Registry::builtin();
    for (code, slug) in SYNTAX_CODES {
        let row = reg
            .get(Code::from_str(code).expect("a code"))
            .unwrap_or_else(|| panic!("{code} is not in CODES.md"));
        assert_eq!(row.slug(), *slug, "{code}");
    }
}

#[test]
fn precedence_loosest_first() {
    assert_eq!(tree("a + b * c"), "(+ a (* b c))");
    assert_eq!(tree("a * b + c"), "(+ (* a b) c)");
    assert_eq!(tree("a - b - c"), "(- (- a b) c)");
    assert_eq!(tree("not a and b"), "(and (not a) b)");
    assert_eq!(tree("a and b and c"), "(and (and a b) c)");
    assert_eq!(tree("a == b and c != d"), "(and (== a b) (!= c d))");
    assert_eq!(tree("a .. b ++ c"), "(.. a (++ b c))");
    assert_eq!(tree("x +/- 1mV"), "(+/- x 1mV)");
    assert_eq!(tree("lo ..= hi"), "(..= lo hi)");
    assert_eq!(tree("a |> f |> g"), "(|> (|> a f) g)");
    assert_eq!(tree("always a implies b"), "(always (implies a b))");
    assert_eq!(tree("a implies b within d"), "(within (implies a b) d)");
    assert_eq!(
        tree("try f() within d orelse g"),
        "(orelse (try (within f() d)) g)"
    );
    assert_eq!(tree("(a | b) & c"), "(& (a | b) c)");
    assert_eq!(tree("a & b & c"), "(& (& a b) c)");
    assert_eq!(tree("(flags & mask) == mask"), "(== (flags & mask) mask)");
    assert_eq!(tree("-40degC + x"), "(+ -40degC x)");
    assert_eq!(tree("a - -b"), "(- a (- b))");
    assert_eq!(tree("x.y(1)[2].z * 2"), "(* x.y(1)[2].z 2)");
    assert_eq!(
        tree("mat<f32, 3, 3>.identity() * v"),
        "(* mat<f32, 3, 3>.identity() v)"
    );
    assert_eq!(tree("x in a..b"), "(in x (.. a b))");
}

#[test]
fn clause_arguments_are_not_operators() {
    // `count -1`, `facing +z`, `residual |y| ..`: a clause word and its argument
    accept("sensor enc: count -1;", QZ);
    accept("x: T in frame.F;", QZ);
    accept("let r = a <= b;", QZ);
}

#[test]
fn R10101_lexical_invalid__refuse() {
    refuse("let x = .5;", QZ, "R10101", 1, 9);
    refuse("let x = 007;", QZ, "R10101", 1, 9);
}

#[test]
fn R10101_lexical_invalid__accept() {
    accept("let x = 0.5;\nlet f = uart.8n1;\nlet p = j3.3;", QZ);
}

#[test]
fn R10102_reserved_word_as_name__refuse() {
    // refuse_reserved := <HEAD> KW: the span is the KW, not the head (N14-M215)
    refuse("let and = 1;", QZ, "R10102", 1, 5);
    refuse("task in { }", QZ, "R10102", 1, 6);
}

#[test]
fn R10102_reserved_word_as_name__accept() {
    accept("let a = 1;\nlet b = u1.in;", QZ);
}

#[test]
fn R10103_unit_bare_si_prefix__refuse() {
    refuse("let r = 100k;", QZ, "R10103", 1, 9);
    refuse("let c = 4u7;", QZ, "R10103", 1, 9);
}

#[test]
fn R10103_unit_bare_si_prefix__accept() {
    accept("let r = 100kohm;\nlet l = 5m;\nlet t = 1min;", QZ);
}

#[test]
fn R10104_unit_compound_suffix__refuse() {
    refuse("let a = 400mm^2;", QZ, "R10104", 1, 12);
    refuse("let q = 0.5L/s;", QZ, "R10104", 1, 12);
}

#[test]
fn R10104_unit_compound_suffix__accept() {
    accept("let a = 400[mm^2];\nlet q = 0.5[L/s];\nlet h = 5mm/2;", QZ);
}

#[test]
fn R10105_literal_prefix_case_confusable__refuse() {
    refuse("let a = 1mV;\nlet b = 1MV;", QZ, "R10105", 2, 9);
}

#[test]
fn R10105_literal_prefix_case_confusable__accept() {
    accept("let a = 1mV;\nlet b = 2mV;", QZ);
    // numbers differ: not confusable (N14-M215, cuprite 7.19 sensor board)
    accept("let a = 1Mohm;\nlet b = 100mohm;", QZ);
    accept("let a = 1mV;\nlet b = 2MV;", QZ);
}

#[test]
fn R10106_name_case_invalid__refuse() {
    refuse("let _x = 1;", QZ, "R10106", 1, 5);
}

#[test]
fn R10106_name_case_invalid__accept() {
    accept("let x = 1;\nlet _ = r.lost;", QZ);
}

#[test]
fn R10201_syntax_unexpected__refuse() {
    // the PEG reads `a | b` as the bitwise chain and stops before `&`
    refuse("let x = a | b & c;", QZ, "R10201", 1, 15);
    refuse("let x = a & b + c;", QZ, "R10201", 1, 15);
    refuse("let x = c == a & b;", QZ, "R10201", 1, 16);
    refuse("zzz blink { }", QZ, "R10201", 1, 1);
}

#[test]
fn R10201_syntax_unexpected__accept() {
    accept("let x = (a | b) & c;\nlet y = (a & b) + c;", QZ);
}

#[test]
fn R10204_keyword_foreign__refuse() {
    refuse(
        "wire board.tim2.update(1kHz) -> board.adc1.start;",
        QZ,
        "R10204",
        1,
        1,
    );
}

#[test]
fn R10204_keyword_foreign__accept() {
    accept("wire w: bit;", GLN);
}

#[test]
fn R10205_precedence_undefined_between_groups__refuse() {
    refuse("let x = a and b or c;", QZ, "R10205", 1, 17);
    refuse("let x = a & b == c;", QZ, "R10205", 1, 9);
    refuse("require a implies b until c;", QZ, "R10205", 1, 21);
}

#[test]
fn R10205_precedence_undefined_between_groups__accept() {
    accept("let x = (a and b) or c;\nlet y = (a & b) == c;", QZ);
}

#[test]
fn R10206_comparison_chained__refuse() {
    refuse("let x = a < b < c;", QZ, "R10206", 1, 15);
}

#[test]
fn R10206_comparison_chained__accept() {
    accept("let x = a < b and b < c;", QZ);
}

#[test]
fn R10207_operator_whitespace_asymmetric__refuse() {
    refuse("let x = a -b;", QZ, "R10207", 1, 11);
    refuse("let x = a* b;", QZ, "R10207", 1, 10);
}

#[test]
fn R10207_operator_whitespace_asymmetric__accept() {
    accept("let x = a - b;\nlet y = a*b;\nlet z = -1V;", QZ);
}

#[test]
fn R10207_operator_whitespace_asymmetric__unary_tilde_accept() {
    // prefix `~` (grammar `unary`) after a clause word is not a binary operator (X8)
    accept("fn f(a: u8) -> u8 {\n    return ~a;\n}\n", QZ);
    accept(
        "fn f(a: u8) -> u8 {\n    let b = ~a;\n    return b;\n}\n",
        QZ,
    );
}

#[test]
fn R10208_unit_type_parens__refuse() {
    refuse("fn f() -> () { }", QZ, "R10208", 1, 11);
    refuse("let x = push(());", QZ, "R10208", 1, 14);
}

#[test]
fn R10208_unit_type_parens__accept() {
    accept("fn f() -> void { y.push(); }", QZ);
}

#[test]
fn R10209_elab_list_empty__refuse() {
    refuse("inst b = blink#()(btn: x);", GLN, "R10209", 1, 15);
}

#[test]
fn R10209_elab_list_empty__accept() {
    accept("inst b = blink(btn: x);", GLN);
}

#[test]
fn R10210_argument_positional_after_named__refuse() {
    refuse("let x = f(a: 1, 2);", QZ, "R10210", 1, 10);
    refuse("let x = f(a: 1, ..r);", QZ, "R10210", 1, 10);
}

#[test]
fn R10210_argument_positional_after_named__accept() {
    accept(
        "let x = f(2, a: 1);\nlet y = m.to(rot3<f32, repr: quat>, .check);\nfn g(a: u8, b) { }",
        QZ,
    );
}

#[test]
fn R10212_keyword_near_miss__refuse() {
    refuse("tsak blink { }", QZ, "R10212", 1, 1);
}

#[test]
fn R10212_keyword_near_miss__accept() {
    accept("task blink { }", QZ);
}

#[test]
fn diagnostics_convert_to_regolith_diag() {
    let src = "const x = 1;\nconst y = a and b or c;\n";
    let r = parse(src, QZ);
    let d = r.diagnostics[0].to_diag("src/main.qz", &LineIndex::new(src));
    assert_eq!(d.code(), Code::from_str("R10205").unwrap());
}

/// Every diagnostic code of `src`, in order.
fn codes(src: &str, p: Option<Product>) -> Vec<&'static str> {
    parse(src, p).diagnostics.iter().map(|d| d.code).collect()
}

#[test]
fn R10201_syntax_unexpected__tight_lt_refuse() {
    // a `<` tight after a word that opens no valid type arguments (rule X3, CST check 12)
    refuse("let x = i<n;", QZ, "R10201", 1, 10);
    refuse("let x = i<n;", GLN, "R10201", 1, 10);
    refuse("let x = f(i<n);", QZ, "R10201", 1, 12);
    refuse("let x = a<b;", QZ, "R10201", 1, 10);
    refuse("let x = f<a < b>;", QZ, "R10201", 1, 10);
    assert_eq!(codes("let x = i<n;", QZ), ["R10201"]);
}

#[test]
fn R10201_syntax_unexpected__type_args_junk_refuse() {
    // a token left after valid type arguments is refused, never dropped
    refuse("let x = a<b>c;", QZ, "R10201", 1, 13);
    refuse("let x = a<b> c;", QZ, "R10201", 1, 14);
    refuse("let x = f(a<b, c>d);", QZ, "R10201", 1, 18);
    refuse("let x = f(a<b, c> d);", GLN, "R10201", 1, 19);
    assert_eq!(codes("let x = a<b>c;", QZ), ["R10201"]);
}

#[test]
fn R10201_syntax_unexpected__juxtaposed_atoms_refuse() {
    refuse("let x = a b;", QZ, "R10201", 1, 11);
    refuse("x = a b;", QZ, "R10201", 1, 7);
    refuse("let x = f(a b);", QZ, "R10201", 1, 13);
    refuse("let x = f(a b);", GLN, "R10201", 1, 13);
}

#[test]
fn R10201_syntax_unexpected__expression_left_over_refuse() {
    for src in ["a<b>c", "i<n", "a b", "f(a b)"] {
        let (_, d) = parse_expression(src, QZ);
        assert!(d.iter().any(|d| d.code == "R10201"), "{src}: {d:?}");
    }
}

#[test]
fn R10201_syntax_unexpected__tight_lt_accept() {
    accept("let x = i < n;", QZ);
    accept("let x = a<b>;", QZ);
    accept("let x = a<b> + 1;", QZ);
    accept("let x: Vec<u8> = y;", QZ);
    accept("let x = f(a < b, c > d);", QZ);
    accept("let x = f(a<b, c>);", QZ);
    accept("let x = g<Vec<u8>>(y);", QZ);
    for src in ["i < n", "a<b>", "a<b> + 1", "f(a < b, c > d)"] {
        let (e, d) = parse_expression(src, QZ);
        assert!(d.is_empty() && e.is_some(), "{src}: {d:?}");
    }
}

#[test]
fn R10207_operator_whitespace_asymmetric__uneven_lt_unchanged() {
    refuse("let x = i <n;", QZ, "R10207", 1, 11);
    refuse("let x = i< n;", QZ, "R10207", 1, 10);
    assert_eq!(codes("let x = i< n;", QZ), ["R10207"]);
    assert_eq!(codes("let x = i <n;", QZ), ["R10207"]);
}

#[test]
fn R10201_syntax_unexpected__type_marker_refuse() {
    // one `?` may start a type and one may follow each prefix constructor; a second is refused
    refuse("let x: ??T = y;", QZ, "R10201", 1, 9);
    refuse("let x: []??T = y;", QZ, "R10201", 1, 11);
    refuse("let x: &??T = y;", QZ, "R10201", 1, 10);
    refuse("let x: &mut ??T = y;", GLN, "R10201", 1, 14);
    refuse("fn f(a: []??T) -> void {}", QZ, "R10201", 1, 12);
    refuse("fn f() -> []??T {}", QZ, "R10201", 1, 14);
    // a `?` with no type after it
    refuse("let x: []? = y;", QZ, "R10201", 1, 10);
    refuse("let x: &? = y;", QZ, "R10201", 1, 9);
    assert_eq!(codes("let x: []??T = y;", QZ), ["R10201"]);
}

#[test]
fn R10201_syntax_unexpected__type_junk_refuse() {
    refuse("let x: []%% = y;", QZ, "R10201", 1, 10);
    refuse("let x: []%% = y;", GLN, "R10201", 1, 10);
    refuse("const x: &%% = y;", QZ, "R10201", 1, 11);
    refuse("fn f(a: []%%) -> void {}", QZ, "R10201", 1, 11);
    refuse("fn f(a: []%% T) -> void {}", QZ, "R10201", 1, 11);
    refuse("fn f() -> []%% {}", QZ, "R10201", 1, 13);
    refuse("let x: [] = y;", QZ, "R10201", 1, 8);
    assert_eq!(codes("let x: []%% = y;", QZ), ["R10201"]);
}

#[test]
fn R10201_syntax_unexpected__type_marker_accept() {
    for ty in [
        "[]?T",
        "[4]?T",
        "&?T",
        "&mut ?T",
        "[]?T!E",
        "&?T!E",
        "[4]?T!E",
        "?[]?T",
        "[][]?T",
        "[]?&T",
        "?T",
        "[]u8",
        "&mut u8",
        "[V]<f32>",
        "T!E",
        "T!(E | F)",
    ] {
        accept(&format!("let x: {ty} = y;"), QZ);
        accept(&format!("let x: {ty} = y;"), GLN);
        accept(&format!("fn f(a: {ty}) -> {ty} {{}}"), QZ);
    }
    // `T!?` and a qualifier before `?` are not read by this check
    assert!(!codes("let x: T!? = y;", QZ).contains(&"R10201"));
    assert!(!codes("let x: secret ?T = y;", QZ).contains(&"R10201"));
    // a bracket group in a value position is a literal, not a type constructor
    accept("x = f(items: [1, 2], other: []);", QZ);
}

#[test]
fn R10201_syntax_unexpected__state_bracket_with_a_space_refuse() {
    // `Valve [Closed]`: no element type follows, so the bracket cannot be an array type (R2-02)
    refuse("let v: Valve [Closed] = x;", QZ, "R10201", 1, 14);
    refuse(
        "fn f(v: &mut Valve [Closed | Open]) -> void {}",
        QZ,
        "R10201",
        1,
        20,
    );
}

#[test]
fn R10201_syntax_unexpected__state_bracket_refuse() {
    // a state bracket (rule X9) is a state set, one arrow, then `, on <outcome> -> <states>` exits
    // a `[` after the type with a space is not a state bracket
    refuse("let v: Valve [Closed -> Open] = x;", QZ, "R10201", 1, 14);
    // an empty bracket
    refuse("let v: Valve[] = x;", QZ, "R10201", 1, 13);
    // nothing follows a state bracket in angle brackets
    refuse("let v: Valve[Closed]<r> = x;", QZ, "R10201", 1, 21);
    // a state is never inside `<..>`
    refuse("let v: Valve<Closed -> Open> = x;", QZ, "R10201", 1, 21);
    // a second arrow
    refuse(
        "let v: Valve[Closed -> Open -> Shut] = x;",
        QZ,
        "R10201",
        1,
        29,
    );
    // a state has the case of a type name
    refuse("let v: Valve[closed -> open] = x;", QZ, "R10201", 1, 14);
    refuse("let v: Valve[on Stuck -> Fault] = x;", QZ, "R10201", 1, 14);
    refuse("let v: Valve[-> Open] = x;", QZ, "R10201", 1, 14);
    refuse("let v: Valve[Closed ->] = x;", QZ, "R10201", 1, 23);
    // an exit names `on`, an outcome, an arrow and states
    refuse(
        "let v: Valve[Closed -> Open, on Stuck] = x;",
        QZ,
        "R10201",
        1,
        38,
    );
    refuse(
        "let v: Valve[Closed -> Open, Stuck -> Fault] = x;",
        QZ,
        "R10201",
        1,
        30,
    );
    // a `;` ends the bracket's entry: the group is unclosed
    assert!(codes("fn f(v: Valve[Closed -> Open; on Stuck -> Fault]) {}", QZ).contains(&"R10201"));
    // in a parameter and a result
    refuse(
        "fn f(v: &mut Valve[closed -> open]) {}",
        QZ,
        "R10201",
        1,
        20,
    );
    refuse("fn f() -> Valve[on Stuck -> Fault] {}", QZ, "R10201", 1, 17);
}

#[test]
fn R10201_syntax_unexpected__state_exit_without_arrow_refuse() {
    // CST check 16: an exit stands only in a bracket that has the arrow of the normal return
    refuse(
        "let v: Valve[Opening, on Stuck -> Fault] = x;",
        QZ,
        "R10201",
        1,
        23,
    );
    refuse(
        "fn f(v: &mut Valve[Open, on error -> Fault]) {}",
        QZ,
        "R10201",
        1,
        26,
    );
    assert_eq!(
        codes("let v: Valve[Opening, on Stuck -> Fault] = x;", QZ),
        ["R10201"]
    );
}

#[test]
fn R10201_syntax_unexpected__state_revision_refuse() {
    // `@` glued on both sides makes the digits a revision; `Dev @2[Open]` is refused
    refuse("let d: Dev @2[Open] = x;", QZ, "R10201", 1, 12);
    refuse("fn f(d: Dev @2[Open]) {}", QZ, "R10201", 1, 13);
}

#[test]
fn R10201_syntax_unexpected__state_bracket_accept() {
    for ty in [
        "Valve[Closed]",
        "Valve[Open | Closed]",
        "Valve[Closed -> Open]",
        "Valve[A | B -> C]",
        "Valve[A -> B | C]",
        "Valve[Opening -> Open, on Stuck -> Fault]",
        "Valve[Opening -> Open, on Stuck | Jammed -> Fault, on error -> Shut]",
        "Valve[Opening -> Open, on .jammed -> Fault]",
        "Valve[Opening -> Open, on true | false | none -> Fault]",
        "Valve[Closed -> Open, on error -> Fault,]",
        "Transfer<T>[Running]",
        "Transfer<Vec<u8>>[Running -> Done]",
        "Dev@2[Open]",
        "Dev@2",
        "mod.Valve[Closed]",
        "?Valve[Open]",
        "[]?Valve[Open]",
        "[4]Tank[Full]",
        "&mut Valve[Closed -> Open]",
        "?Valve[Open]!Fault",
        // no stage-1 refusal: stage 2 refuses these (the codes ticket)
        "Valve[Closed, Open]",
        "Valve[Closed][Open]",
        "Flash<Locked>",
        "u8[64]",
    ] {
        accept(&format!("let v: {ty} = x;"), QZ);
        accept(&format!("fn f(v: {ty}) -> {ty} {{}}"), QZ);
    }
    accept("fn f(d: Dev@2[Open]) { }", QZ);
    accept("let y = x@2[V];", QZ);
    accept("let y = x @ 2[V];", QZ);
}

#[test]
fn state_words_underscore_same_cancelled_parse() {
    // N14-M242: `_` any state, `same` the state the handle came in with, `cancelled` an outcome
    for src in [
        "fn shut(v: &mut Valve[_ -> Closed]) { }",
        "fn open_up(v: &mut Valve[Closed -> Open, on error -> _]) -> void!Stuck { }",
        "fn open_up(v: &mut Valve[Closed | Open -> Open, on error | cancelled -> same]) -> void!Stuck { }",
        "fn await_open(v: &mut Valve[Opening -> Open, on Stuck -> Fault, on cancelled -> Opening]) -> void!Stuck { }",
        "fn poke(v: &mut Valve[_ -> same]);",
        "fn poke(v: &mut Valve[_ -> _]);",
        "fn poke(v: &mut Valve[_]);",
        "let v: Valve[Closed -> Open, on cancelled -> Fault] = x;",
        "let v: Valve[Closed -> same] = x;",
    ] {
        accept(src, QZ);
    }
}

#[test]
fn R10201_syntax_unexpected__state_words_refuse() {
    // N14-M242: where each word may stand is a parser fact only here
    // `same` is after an arrow only
    refuse("let v: Valve[same -> Open] = x;", QZ, "R10201", 1, 14);
    // and alone
    refuse("let v: Valve[_ -> same | Open] = x;", QZ, "R10201", 1, 24);
    refuse(
        "let v: Valve[Closed -> Open, on Stuck -> Open | same] = x;",
        QZ,
        "R10201",
        1,
        49,
    );
    // `_` is never in a `|` list
    refuse("let v: Valve[_ | Open -> Open] = x;", QZ, "R10201", 1, 16);
    refuse("let v: Valve[Open | _ -> Open] = x;", QZ, "R10201", 1, 21);
    refuse("let v: Valve[Open -> Open | _] = x;", QZ, "R10201", 1, 29);
    // `any` is no word of the bracket
    refuse("let v: Valve[any -> Closed] = x;", QZ, "R10201", 1, 14);
    // `cancelled` is an outcome, not a state
    refuse("let v: Valve[Open -> cancelled] = x;", QZ, "R10201", 1, 22);
}
