//! `fmt` contract (IC-CST, lithos 3.2 `lithos fmt` canonical layout, 10.1 Determinism): trivia
//! only plus the token-level canonical forms it lists; `fmt(fmt(b)) == fmt(b)`.

use std::fs;
use std::path::{Path, PathBuf};

use regolith_syntax::{Product, TokenKind, fmt, lex};

fn q(src: &str) -> String {
    fmt(src, Some(Product::Quartzite))
}

#[test]
fn crlf_and_trailing_whitespace() {
    // `let` is an item head: a top-level item gets its blank line
    assert_eq!(
        q("let a = 1;  \r\nlet b = 2;\t\r\n"),
        "let a = 1;\n\nlet b = 2;\n"
    );
}

#[test]
fn final_newline_and_edge_blank_lines() {
    assert_eq!(q("\n\nlet a = 1;"), "let a = 1;\n");
    assert_eq!(q("let a = 1;\n\n\n"), "let a = 1;\n");
    assert_eq!(q(""), "");
}

#[test]
fn blank_line_runs_collapse_to_one() {
    assert_eq!(
        q("let a = 1;\n\n\n\nlet b = 2;\n"),
        "let a = 1;\n\nlet b = 2;\n"
    );
}

#[test]
fn four_space_indent_by_bracket_depth() {
    let src = "fn f() {\nlet a = 1;\n\t  if a {\n  b(\n1,\n2,\n  );\n}\n}\n";
    let want = "fn f() {\n    let a = 1;\n    if a {\n        b(\n            1,\n            2,\n        );\n    }\n}\n";
    assert_eq!(q(src), want);
}

#[test]
fn openers_on_one_line_indent_once() {
    let src = "f({\na: 1,\n});\n";
    assert_eq!(q(src), "f({\n    a: 1,\n});\n");
}

#[test]
fn comment_lines_follow_the_indent() {
    let src = "fn f() {\n// note   \n        let a = 1; // tail  \n}\n";
    assert_eq!(q(src), "fn f() {\n    // note\n    let a = 1; // tail\n}\n");
}

#[test]
fn no_hand_alignment() {
    assert_eq!(q("let a    = 1;   // x\n"), "let a = 1; // x\n");
}

#[test]
fn hex_upper_case_prefix_lower() {
    assert_eq!(q("let m = 0xdead_beef;\n"), "let m = 0xDEAD_BEEF;\n");
}

#[test]
fn digit_groups_of_three_from_five_integer_digits() {
    assert_eq!(q("let a = 12345;\n"), "let a = 12_345;\n");
    assert_eq!(q("let a = 1234;\n"), "let a = 1234;\n");
    assert_eq!(q("let a = 1_0000.25ohm;\n"), "let a = 10_000.25ohm;\n");
    assert_eq!(q("let a = 1234567e3Hz;\n"), "let a = 1_234_567e3Hz;\n");
    // the fraction and a package code are never regrouped
    assert_eq!(q("let a = 0.123456;\n"), "let a = 0.123456;\n");
}

#[test]
fn semicolon_after_declaration_body_dropped() {
    assert_eq!(q("fn f() {\n    a();\n};\n"), "fn f() {\n    a();\n}\n");
}

#[test]
fn one_blank_line_between_top_level_items() {
    let src = "fn f() {}\nfn g() {}\n/// doc\nfn h() {}\n";
    assert_eq!(q(src), "fn f() {}\n\nfn g() {}\n\n/// doc\nfn h() {}\n");
}

#[test]
fn strings_untouched() {
    let src = "let s = \"a    b\\t  \";\n";
    assert_eq!(q(src), src);
}

// ---- the corpus ----

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else if p
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Product::from_extension)
            .is_some()
        {
            out.push(p);
        }
    }
}

/// The significant tokens of `src` with the canonical forms `fmt` may apply undone: hex digits
/// lower case, `_` digit groups removed, and a `;` right after a `}` dropped.
fn significant(src: &str) -> Vec<(TokenKind, String)> {
    let mut out: Vec<(TokenKind, String)> = Vec::new();
    for t in lex(src) {
        if t.kind.is_trivia() {
            continue;
        }
        let text = t.text(src);
        let norm = match t.kind {
            TokenKind::Hex => text.to_ascii_lowercase().replace('_', ""),
            TokenKind::Number => text.replace('_', ""),
            _ => text.to_owned(),
        };
        if t.kind == TokenKind::Punct
            && norm == ";"
            && out
                .last()
                .is_some_and(|(k, s)| *k == TokenKind::Punct && s == "}")
        {
            continue;
        }
        out.push((t.kind, norm));
    }
    out
}

#[test]
fn corpus_idempotent_and_token_preserving() {
    let root = repo_root();
    let mut files = Vec::new();
    walk(&root.join("conformance"), &mut files);
    files.sort();
    assert!(files.len() > 500, "corpus not found");
    let mut problems = Vec::new();
    let mut changed = 0usize;
    for path in &files {
        let rel = path.strip_prefix(&root).unwrap().display().to_string();
        let Ok(src) = fs::read_to_string(path) else {
            continue;
        };
        let product = path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(Product::from_extension);
        let once = fmt(&src, product);
        let twice = fmt(&once, product);
        if once != src {
            changed += 1;
        }
        if twice != once {
            problems.push(format!("{rel}: fmt not idempotent"));
        }
        if significant(&once) != significant(&src) {
            problems.push(format!("{rel}: fmt changed a significant token"));
        }
        if once.contains('\r') || once.lines().any(|l| l.ends_with(' ') || l.ends_with('\t')) {
            problems.push(format!("{rel}: CR or trailing whitespace left"));
        }
        if !once.is_empty() && (!once.ends_with('\n') || once.ends_with("\n\n")) {
            problems.push(format!("{rel}: file end not one LF"));
        }
    }
    println!(
        "fmt corpus: {} files, {changed} not yet canonical",
        files.len()
    );
    assert!(
        problems.is_empty(),
        "{} fmt problems:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

#[test]
fn state_bracket_with_the_same_state_collapses_to_one() {
    assert_eq!(
        q("fn f(v: &mut Valve[Closed -> Closed]) -> void {}\n"),
        "fn f(v: &mut Valve[Closed]) -> void {}\n"
    );
    assert_eq!(
        q("let v: Valve[ Open  ->  Open ] = x;\n"),
        "let v: Valve[Open] = x;\n"
    );
    // idempotent
    let once = q("let v: Valve[Closed -> Closed] = x;\n");
    assert_eq!(q(&once), once);
}

#[test]
fn state_bracket_keeps_what_is_not_the_same_single_state() {
    for src in [
        "let v: Valve[Closed -> Open] = x;\n",
        "let v: Valve[Closed -> Closed, on Stuck -> Fault] = x;\n",
        "let v: Valve[A | B -> A | B] = x;\n",
        "let v: Valve[Closed] = x;\n",
        "let v: Dev@2[Open] = x;\n",
    ] {
        assert_eq!(q(src), src, "{src}");
    }
}

/// `catch` is laid out as `orelse` is (row R7-01): after a closing brace, before a block, at the
/// start of a continued line.
#[test]
fn catch_is_laid_out_as_orelse() {
    for src in [
        "fn f() {\nlet v = g() orelse {\nreturn;\n};\nlet w = g()\norelse 0;\n}\nfn h() { let x = w() orelse { 1 }\norelse 2; }\n",
        "fn f() {\nlet v = g() catch {\nreturn;\n};\nlet w = g()\ncatch 0;\n}\n",
    ] {
        let out = q(src);
        assert_eq!(q(&out), out, "idempotent: {src:?}");
    }
    let with = |word: &str| {
        q(&format!(
            "fn f() {{\nlet v = g() {word} {{\nreturn;\n}};\n  let w = g()\n {word} 0;\nif g() {{ 1 }} {word} {{ 2 }}\n}}\n"
        ))
    };
    assert_eq!(with("catch"), with("orelse").replace("orelse", "catch"));
}
