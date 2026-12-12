//! Exit classes (lithos 10.1, Exit classes; decisions Q126, Q267).
//!
//! A run exits by the highest class among the codes it raises at level `error`, in the order
//! 5, 4, 3, 2, 1, 0. The listed codes are the table's classes 2 to 5; every other code at level
//! `error` is a design refusal (class 1), and a run with none exits 0.

use lithos_protocol::Severity;

use crate::stream::Record;

/// Class 2: infrastructure, retryable.
const CLASS_2: [&str; 10] = [
    "M00106", "M00109", "M00110", "M00114", "M00116", "M00122", "T50302", "T50303", "T50305",
    "T50307",
];
/// Class 3: tool defect.
const CLASS_3: [&str; 3] = ["R26310", "R26345", "R26334"];
/// Class 4: readonly would write.
const CLASS_4: [&str; 1] = ["M00115"];
/// Class 5: integrity, never retried.
const CLASS_5: [&str; 9] = [
    "M00108", "M00112", "M00113", "M00118", "P00201", "P00207", "R00810", "T50304", "T50306",
];

/// The exit class of `code` raised at level `error`.
pub fn exit_class(code: &str) -> i32 {
    if CLASS_5.contains(&code) {
        5
    } else if CLASS_4.contains(&code) {
        4
    } else if CLASS_3.contains(&code) {
        3
    } else if CLASS_2.contains(&code) {
        2
    } else {
        1
    }
}

/// The exit a run with these records must have: the highest class of its `error` diagnostics.
pub fn expected_exit(records: &[Record]) -> i32 {
    records
        .iter()
        .filter_map(|r| match r {
            Record::Diagnostic(d) if d.severity == Severity::Error => Some(exit_class(&d.code)),
            _ => None,
        })
        .max()
        .unwrap_or(0)
}
