//! The exit-class table (lithos 10.1, Exit codes and machine output; decisions Q126, Q267).
//!
//! A run exits by the highest class among the codes it raises at level `error`, in the order
//! 5, 4, 3, 2, 1, 0. The listed codes are the table's classes 2 to 5; every other code at level
//! `error` is a design refusal (class 1), and a run with none exits 0. This is the one copy the
//! `lithos` binary and the conformance runner share.

/// Class 2: infrastructure, retryable.
pub const CLASS_2: [&str; 10] = [
    "M00106", "M00109", "M00110", "M00114", "M00116", "M00122", "T50302", "T50303", "T50305",
    "T50307",
];
/// Class 3: tool defect.
pub const CLASS_3: [&str; 3] = ["R26310", "R26345", "R26334"];
/// Class 4: readonly would write.
pub const CLASS_4: [&str; 1] = ["M00115"];
/// Class 5: integrity, never retried.
pub const CLASS_5: [&str; 9] = [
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

/// The exit of a run: the highest class among the codes it raised at level `error`, 0 for none.
pub fn run_exit<'a>(raised_at_error: impl IntoIterator<Item = &'a str>) -> i32 {
    raised_at_error
        .into_iter()
        .map(exit_class)
        .max()
        .unwrap_or(0)
}
