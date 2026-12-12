//! Exit classes (lithos 10.1, Exit classes; U-D22, decisions Q126, Q267).
//!
//! A run exits by the highest class among the codes it raises at level `error`, in the order
//! 5, 4, 3, 2, 1, 0. Codes listed in classes 2 to 5 take that class; every other code at level
//! `error` is a design refusal. The table's context clauses ("where they refuse", notes in plain
//! `check`) are the caller's: a code the caller reports as a note is not at level `error`.

use crate::Code;
use crate::level::Severity;

/// One exit class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExitClass {
    /// 0: a clean run.
    Success,
    /// 1: a design refusal; fix the workspace.
    Design,
    /// 2: infrastructure; retry after the environment is repaired.
    Infrastructure,
    /// 3: a tool defect; report against the toolchain.
    ToolDefect,
    /// 4: a readonly run would write.
    ReadonlyWouldWrite,
    /// 5: integrity; never retried.
    Integrity,
}

impl ExitClass {
    /// The process exit code.
    pub fn code(self) -> i32 {
        match self {
            ExitClass::Success => 0,
            ExitClass::Design => 1,
            ExitClass::Infrastructure => 2,
            ExitClass::ToolDefect => 3,
            ExitClass::ReadonlyWouldWrite => 4,
            ExitClass::Integrity => 5,
        }
    }
}

const CLASS_2: [&str; 10] = [
    "M00106", "M00109", "M00110", "M00114", "M00116", "M00122", "T50302", "T50303", "T50305",
    "T50307",
];
const CLASS_3: [&str; 3] = ["R26310", "R26345", "R26334"];
const CLASS_4: [&str; 1] = ["M00115"];
const CLASS_5: [&str; 9] = [
    "M00108", "M00112", "M00113", "M00118", "P00201", "P00207", "R00810", "T50304", "T50306",
];

/// The exit class of `code` raised at level `error`.
pub fn exit_class(code: Code) -> ExitClass {
    let s = code.to_string();
    let s = s.as_str();
    if CLASS_5.contains(&s) {
        ExitClass::Integrity
    } else if CLASS_4.contains(&s) {
        ExitClass::ReadonlyWouldWrite
    } else if CLASS_3.contains(&s) {
        ExitClass::ToolDefect
    } else if CLASS_2.contains(&s) {
        ExitClass::Infrastructure
    } else {
        ExitClass::Design
    }
}

/// The exit of a run that raised these codes at these levels.
pub fn run_exit(raised: impl IntoIterator<Item = (Code, Severity)>) -> ExitClass {
    raised
        .into_iter()
        .filter(|&(_, s)| s == Severity::Error)
        .map(|(c, _)| exit_class(c))
        .max()
        .unwrap_or(ExitClass::Success)
}
