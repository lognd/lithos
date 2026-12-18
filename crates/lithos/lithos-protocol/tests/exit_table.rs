//! `lithos-protocol::exit_table` (ticket LC2): the exit-class table of lithos 10.1 exists once.
//!
//! Spec: lithos 10.1 Exit codes and machine output (decisions Q126, Q267): classes 2 to 5 list
//! their codes; every other code at level `error` is a design refusal (class 1).

use lithos_protocol::exit::{CLASS_2, CLASS_3, CLASS_4, CLASS_5, exit_class};

#[test]
fn every_listed_code_has_its_class() {
    for c in CLASS_2 {
        assert_eq!(exit_class(c), 2, "{c}");
    }
    for c in CLASS_3 {
        assert_eq!(exit_class(c), 3, "{c}");
    }
    for c in CLASS_4 {
        assert_eq!(exit_class(c), 4, "{c}");
    }
    for c in CLASS_5 {
        assert_eq!(exit_class(c), 5, "{c}");
    }
}

#[test]
fn an_unlisted_code_is_a_design_refusal() {
    for c in ["M00104", "M00125", "R25201", "M00129", "", "not a code"] {
        assert_eq!(exit_class(c), 1, "{c:?}");
    }
}

#[test]
fn the_classes_are_disjoint_and_the_table_is_the_spec_table() {
    let all: Vec<&str> = [&CLASS_2[..], &CLASS_3[..], &CLASS_4[..], &CLASS_5[..]].concat();
    let mut sorted = all.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), all.len(), "a code is listed in two classes");
    assert_eq!(all.len(), 10 + 3 + 1 + 9);
}

/// The table of `regolith-diag` (the kernel's own copy) must say the same; a drift is a defect.
#[test]
fn it_agrees_with_regolith_diag() {
    for c in [&CLASS_2[..], &CLASS_3[..], &CLASS_4[..], &CLASS_5[..]].concat() {
        let code: regolith_diag::Code = c.parse().expect("a registered code literal");
        assert_eq!(regolith_diag::exit_class(code).code(), exit_class(c), "{c}");
    }
}

/// The conformance runner imports the table; its `exit.rs` holds no literal table of its own.
#[test]
fn conformance_exit_rs_holds_no_literal_table() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../lithos-conformance/src/exit.rs"
    );
    let src = std::fs::read_to_string(path).expect("exit.rs is readable");
    for c in [&CLASS_2[..], &CLASS_3[..], &CLASS_4[..], &CLASS_5[..]].concat() {
        assert!(!src.contains(&format!("\"{c}\"")), "exit.rs spells {c}");
    }
    assert!(
        src.contains("lithos_protocol::exit"),
        "exit.rs does not import the table"
    );
}
