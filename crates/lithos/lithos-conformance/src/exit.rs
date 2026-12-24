//! Exit classes (lithos 10.1, Exit classes; decisions Q126, Q267).
//!
//! A run exits by the highest class among the codes it raises at level `error`, in the order
//! 5, 4, 3, 2, 1, 0. The listed codes are the table's classes 2 to 5; every other code at level
//! `error` is a design refusal (class 1), and a run with none exits 0.

use lithos_protocol::Severity;

use crate::stream::Record;

pub use lithos_protocol::exit::exit_class;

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
