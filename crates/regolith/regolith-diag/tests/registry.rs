//! IC-DIAG `Registry`: the rows of CODES.md, one per code; duplicate code or slug fails the build.

use regolith_diag::{
    Code, Diagnostic, Emitter, KernelStep, Product, Registry, Severity, Tier, render_json,
};

fn code(s: &str) -> Code {
    s.parse().expect(s)
}

#[test]
fn the_builtin_registry_loads_every_row_of_codes_md() {
    let r = Registry::builtin();
    // The expected count is the sum of the "(N codes)" lines of the CODES.md Contents list, so a
    // registry merge that updates its index does not also need a test edit; a parser that drops
    // or double-counts a row still fails. At ~VTBBTGT (f901ae1) that sum is 1374.
    let text = include_str!("../../../../docs/spec/CODES.md");
    let indexed: usize = text
        .lines()
        .filter(|l| l.starts_with("- [") && l.ends_with(" codes)"))
        .map(|l| {
            let n = l.rsplit_once('(').expect(l).1.trim_end_matches(" codes)");
            n.parse::<usize>().expect(l)
        })
        .sum();
    assert!(indexed >= 1374, "CODES.md Contents lost rows: {indexed}");
    assert_eq!(r.rows().len(), indexed);
}

#[test]
fn a_row_carries_slug_tier_section_owner_and_case() {
    let r = Registry::builtin();
    let row = r.get(code("C50101")).expect("C50101 unconnected_pin");
    assert_eq!(row.slug(), "unconnected_pin");
    assert_eq!(row.tier(), Tier::V0);
    assert_eq!(row.owner(), Product::Cuprite);
    assert_eq!(row.emitter(), &Emitter::Product(Product::Cuprite));
    assert_eq!(row.section(), "cuprite/1.0/01_boards.md");
    assert_eq!(row.cases(), ["conformance/cuprite/C50101_unconnected_pin/"]);
}

#[test]
fn a_role_code_lists_one_case_per_emitter() {
    let r = Registry::builtin();
    let row = r.get(code("C53701")).expect("C53701 current_sampled_early");
    assert_eq!(row.cases().len(), 2);
}

#[test]
fn family_default_emitters_follow_lithos_11_11() {
    let r = Registry::builtin();
    let e = |c: &str| r.get(code(c)).expect(c).emitter().to_string();
    assert_eq!(e("R00801"), "kernel(carry_io)");
    assert_eq!(e("R10101"), "kernel(syntax)");
    assert_eq!(e("R20201"), "kernel(names)");
    assert_eq!(e("R25201"), "kernel(type_spine)");
    assert_eq!(e("R26320"), "kernel(relation_check)");
    assert_eq!(e("R26332"), "kernel(ledger_join)");
    assert_eq!(e("T50302"), "runner");
    assert_eq!(e("M00101"), "cli");
    assert_eq!(e("P00201"), "producer");
    assert_eq!(e("Q03301"), "quartzite");
}

#[test]
fn a_row_that_states_its_emitter_keeps_it() {
    let r = Registry::builtin();
    let row = r.get(code("R26345")).expect("R26345 erasure_violated");
    assert_eq!(row.emitter(), &Emitter::Kernel(KernelStep::Conformance));
}

#[test]
fn emitter_spellings_round_trip() {
    for s in [
        "quartzite",
        "galena",
        "cuprite",
        "hematite",
        "fluorite",
        "kernel(syntax)",
        "kernel(ledger_join)",
        "kernel(registry)",
        "producer",
        "runner",
        "cli",
    ] {
        let e: Emitter = s.parse().expect(s);
        assert_eq!(e.to_string(), s);
    }
    assert!("kernel(nope)".parse::<Emitter>().is_err());
    assert!("lithos".parse::<Emitter>().is_err());
}

#[test]
fn a_fixit_in_the_meaning_column_becomes_the_row_fixit() {
    let r = Registry::builtin();
    let row = r.get(code("M00101")).expect("M00101 lock_mismatch");
    let fix = row.fixit().expect("M00101 has a fix-it");
    assert!(fix.starts_with("`lithos update <package>`"), "{fix}");
    assert!(!row.template().contains("fix-it:"));
}

#[test]
fn a_quoted_template_in_the_meaning_column_becomes_the_row_template() {
    let r = Registry::builtin();
    let row = r.get(code("R25201")).expect("R25201 dimensionless_literal");
    assert!(
        row.template()
            .starts_with("`<literal>` has no unit where `<quantity>` is expected"),
        "{}",
        row.template()
    );
}

#[test]
fn explain_finds_a_row_by_code_or_by_slug() {
    let r = Registry::builtin();
    assert_eq!(
        r.explain("R26332").map(regolith_diag::Row::slug),
        Some("fit_unpinned")
    );
    assert_eq!(
        r.explain("fit_unpinned").map(regolith_diag::Row::code),
        Some(code("R26332"))
    );
    assert!(r.explain("no_such_slug_anywhere").is_none());
}

#[test]
fn a_slug_shared_by_two_letters_is_ambiguous_for_explain_but_legal() {
    let r = Registry::builtin();
    // construct_outside_tier exists under C, F, G and H (RENUMBER R23-5).
    assert!(r.explain("construct_outside_tier").is_none());
    assert!(r.explain("C10001").is_some());
}

const HEAD: &str = "## cuprite\n\n| code and slug | meaning | tier | defining section | conformance case |\n|---|---|---|---|---|\n";

#[test]
fn a_duplicate_code_fails_the_build() {
    let text = format!(
        "{HEAD}| `C50101 a_one` | x | v0 | [s](s.md) | `c/` |\n| `C50101 a_two` | y | v0 | [s](s.md) | `c/` |\n"
    );
    let errs = Registry::from_codes_md(&text).expect_err("duplicate code");
    assert!(
        errs.iter().any(|e| e.to_string().contains("C50101")),
        "{errs:?}"
    );
}

#[test]
fn a_duplicate_slug_within_one_letter_fails_the_build() {
    let text = format!(
        "{HEAD}| `C50101 same` | x | v0 | [s](s.md) | `c/` |\n| `C50102 same` | y | v0 | [s](s.md) | `c/` |\n"
    );
    let errs = Registry::from_codes_md(&text).expect_err("duplicate slug");
    assert!(
        errs.iter().any(|e| e.to_string().contains("same")),
        "{errs:?}"
    );
}

#[test]
fn a_code_whose_letter_is_not_the_section_owner_fails_the_build() {
    let text = format!("{HEAD}| `Q50101 wrong_letter` | x | v0 | [s](s.md) | `c/` |\n");
    assert!(Registry::from_codes_md(&text).is_err());
}

#[test]
fn a_bad_slug_or_tier_fails_the_build() {
    let bad_slug = format!("{HEAD}| `C50101 Not_Snake` | x | v0 | [s](s.md) | `c/` |\n");
    assert!(Registry::from_codes_md(&bad_slug).is_err());
    let bad_tier = format!("{HEAD}| `C50101 ok_slug` | x | v9 | [s](s.md) | `c/` |\n");
    assert!(Registry::from_codes_md(&bad_tier).is_err());
}

#[test]
fn the_retired_table_is_not_registered() {
    let r = Registry::builtin();
    assert!(r.get(code("Q00801")).is_none());
}

#[test]
fn a_non_waivable_code_is_always_error() {
    let r = Registry::builtin();
    let c = code("R10101");
    assert!(!r.get(c).expect("R10101").waivable());
    assert_eq!(r.level(c, Severity::Off), Severity::Error);
    assert_eq!(r.level(c, Severity::Report), Severity::Error);
}

#[test]
fn severity_spells_off_report_error_and_never_warn() {
    assert_eq!(Severity::Off.as_str(), "off");
    assert_eq!(Severity::Report.as_str(), "report");
    assert_eq!(Severity::Error.as_str(), "error");
    assert!("warn".parse::<Severity>().is_err());
    assert_eq!("report".parse::<Severity>(), Ok(Severity::Report));
}

#[test]
fn messages_carry_no_internal_notes() {
    let task_id = |w: &str| {
        let mut c = w
            .trim_start_matches(|c: char| !c.is_ascii_alphanumeric())
            .chars();
        c.next() == Some('N') && c.next().is_some_and(|d| d.is_ascii_digit()) && w.contains('-')
    };
    for row in Registry::builtin().rows() {
        for text in std::iter::once(row.template()).chain(row.fixit()) {
            assert!(
                !text.contains("decision N") && !text.contains("decision Q"),
                "{} {}: {text}",
                row.code(),
                row.slug()
            );
            assert!(
                !text.split_whitespace().any(task_id),
                "{} {}: {text}",
                row.code(),
                row.slug()
            );
        }
    }
    let message = |code: &str| {
        let d = Diagnostic::new(code.parse().unwrap());
        render_json(&d, Registry::builtin()).unwrap()["message"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let unconnected = message("C50101");
    assert!(unconnected.contains("testpoint"), "{unconnected}");
    assert!(
        unconnected.contains("`C50103 internal_node_split`)"),
        "{unconnected}"
    );
}

/// A message cut mid-sentence leaves a code span, quote or parenthesis open.
fn is_closed(text: &str) -> bool {
    let spans: Vec<&str> = text.split('`').collect();
    let prose: String = spans.iter().step_by(2).copied().collect();
    let prose = prose.replace("\\\"", "");
    !spans.len().is_multiple_of(2)
        && prose.matches('"').count().is_multiple_of(2)
        && prose.matches('(').count() <= prose.matches(')').count()
}

#[test]
fn no_rendered_meaning_is_truncated() {
    let cut: Vec<String> = Registry::builtin()
        .rows()
        .iter()
        .flat_map(|r| {
            [Some(r.template()), r.fixit()]
                .into_iter()
                .flatten()
                .filter(|t| !is_closed(t))
                .map(|t| format!("{} {}: {t}", r.code(), r.slug()))
        })
        .collect();
    assert!(cut.is_empty(), "{} cut: {cut:#?}", cut.len());
}

/// The rendered template of a one-row table whose meaning cell is `cell`.
fn rendered(cell: &str) -> String {
    let text = format!("{HEAD}| `C50101 a_one` | {cell} | v0 | [s](s.md) | `c/` |\n");
    let reg = Registry::from_codes_md(&text).expect("one-row table");
    reg.get(code("C50101")).expect("row").template().to_owned()
}

#[test]
fn a_decision_id_nested_in_a_part_is_stripped() {
    assert_eq!(
        rendered("x (a form (decision N14-L762), y)"),
        "x (a form, y)"
    );
    assert_eq!(
        rendered("x (a, b (decision N14-L786), c); tail"),
        "x (a, b, c); tail"
    );
}

#[test]
fn a_nested_part_that_is_only_a_note_goes_whole() {
    assert_eq!(rendered("x (y (decisions N14-L1, N14-L2))"), "x (y)");
    assert_eq!(rendered("x (decision N14-L1 (N14-L2))"), "x");
    assert_eq!(rendered("x (a, (decision N14-L1), b)"), "x (a, b)");
}

#[test]
fn nesting_is_stripped_to_a_bounded_depth_without_panic() {
    let deep = format!("x {}decision N14-L1{}", "(a ".repeat(40), ")".repeat(40));
    // Past the depth cap the part is kept as written; it must not overflow or panic.
    assert!(rendered(&deep).starts_with('x'));
}

#[test]
fn a_task_id_is_a_whole_token() {
    // A clause naming a decision goes; a clause naming a table does not.
    assert_eq!(rendered("keep; see N14-Table"), "keep; see N14-Table");
    assert_eq!(rendered("keep; decision N14-L763"), "keep");
    // The caller trims one trailing punctuation mark.
    assert_eq!(rendered("keep; see N14-L763."), "keep");
    assert_eq!(rendered("keep; see N14-L763,"), "keep");
    // Not ids: no digits after the letter, no task number, a longer tail.
    assert_eq!(rendered("keep; see N14-L"), "keep; see N14-L");
    assert_eq!(rendered("keep; see N-L1"), "keep; see N-L1");
    assert_eq!(rendered("keep; see N14-Lfoo-bar"), "keep; see N14-Lfoo-bar");
    assert_eq!(rendered("keep; see N14-L7x"), "keep; see N14-L7x");
}

#[test]
fn q25517_keeps_its_form_list_with_a_nested_decision_id() {
    let cell = "a valid `pct` form the compiler does not build (`pct<u32>`, division of a `pct` by a divisor that is not a compile-time constant (decision N14-L786), `.wrap` on a decimal scale); the message names it and the binary or `.to` workaround";
    let msg = rendered(cell);
    assert!(
        !msg.contains("N14-L786") && !msg.contains("decision"),
        "{msg}"
    );
    assert!(msg.contains("`.wrap` on a decimal scale"), "{msg}");
    assert!(msg.contains("the message names it"), "{msg}");
}

#[test]
fn no_rendered_text_has_empty_parentheses_or_a_dangling_separator() {
    let bad = |t: &str| {
        // Code spans quote source text such as `()`.
        let prose: String = t
            .split('`')
            .enumerate()
            .map(|(i, s)| if i % 2 == 1 { "x" } else { s })
            .collect();
        [" ()", "(, ", "(; ", ", )", "; )", ", ,", "; ;"]
            .iter()
            .any(|p| prose.contains(p))
            || prose.trim_end().ends_with([',', ';'])
    };
    let found: Vec<String> = Registry::builtin()
        .rows()
        .iter()
        .flat_map(|r| {
            [Some(r.template()), r.fixit()]
                .into_iter()
                .flatten()
                .filter(|t| bad(t))
                .map(|t| format!("{} {}: {t}", r.code(), r.slug()))
        })
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}
