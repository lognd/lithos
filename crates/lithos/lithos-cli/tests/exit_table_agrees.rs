//! `lithos-cli::exit_table_agrees` (ticket LC2): the table of `lithos-protocol` and the kernel's
//! own copy in `regolith-diag` say the same. `lithos-protocol` is layer 0 and may not depend on
//! `regolith-diag` (model: noflow), so the cross-check lives with the binary that uses both.

use lithos_protocol::exit::{CLASS_2, CLASS_3, CLASS_4, CLASS_5, exit_class};

/// A drift between the two tables is a defect.
#[test]
fn it_agrees_with_regolith_diag() {
    for c in [&CLASS_2[..], &CLASS_3[..], &CLASS_4[..], &CLASS_5[..]].concat() {
        let code: regolith_diag::Code = c.parse().expect("a registered code literal");
        assert_eq!(regolith_diag::exit_class(code).code(), exit_class(c), "{c}");
    }
}
