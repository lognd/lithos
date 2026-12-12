//! Exit classes (lithos 10.1, Exit classes; U-D22, decisions Q126, Q267).

use regolith_diag::{Code, ExitClass, Severity, exit_class, run_exit};

fn code(s: &str) -> Code {
    s.parse().expect(s)
}

#[test]
fn listed_codes_take_their_class() {
    for (c, class) in [
        ("M00106", ExitClass::Infrastructure),
        ("M00109", ExitClass::Infrastructure),
        ("T50307", ExitClass::Infrastructure),
        ("R26310", ExitClass::ToolDefect),
        ("R26345", ExitClass::ToolDefect),
        ("R26334", ExitClass::ToolDefect),
        ("M00115", ExitClass::ReadonlyWouldWrite),
        ("M00108", ExitClass::Integrity),
        ("P00207", ExitClass::Integrity),
        ("R00810", ExitClass::Integrity),
        ("T50306", ExitClass::Integrity),
    ] {
        assert_eq!(exit_class(code(c)), class, "{c}");
    }
}

#[test]
fn every_other_code_is_a_design_refusal() {
    for c in ["R26311", "P00206", "C50101", "Q03301", "R25201", "M00104"] {
        assert_eq!(exit_class(code(c)), ExitClass::Design, "{c}");
    }
}

#[test]
fn exit_numbers_are_zero_to_five() {
    assert_eq!(ExitClass::Success.code(), 0);
    assert_eq!(ExitClass::Design.code(), 1);
    assert_eq!(ExitClass::Infrastructure.code(), 2);
    assert_eq!(ExitClass::ToolDefect.code(), 3);
    assert_eq!(ExitClass::ReadonlyWouldWrite.code(), 4);
    assert_eq!(ExitClass::Integrity.code(), 5);
}

#[test]
fn a_run_exits_by_the_highest_class_of_its_error_codes() {
    let run = [
        (code("C50101"), Severity::Error),
        (code("M00109"), Severity::Error),
        (code("M00108"), Severity::Report),
    ];
    assert_eq!(run_exit(run), ExitClass::Infrastructure);
}

#[test]
fn a_design_refusal_never_hides_an_integrity_finding() {
    let run = [
        (code("R26311"), Severity::Error),
        (code("M00112"), Severity::Error),
    ];
    assert_eq!(run_exit(run), ExitClass::Integrity);
}

#[test]
fn a_run_with_no_error_exits_zero() {
    assert_eq!(run_exit([]), ExitClass::Success);
    assert_eq!(
        run_exit([
            (code("C50101"), Severity::Report),
            (code("C50101"), Severity::Off)
        ]),
        ExitClass::Success
    );
}
