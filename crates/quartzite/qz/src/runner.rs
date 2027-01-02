//! The `qz test` runner (quartzite 28.3, lithos 11.2; decision N14-L474).
//!
//! Every test item of a member's test sources is judged one of: executed and passed, executed and
//! failed, waived (`skip assumed(..)`, a counted waiver, 28.3), refused (`skip` with no waiver,
//! `T10101 skip_without_waiver`) or not executed. A test this runner cannot execute is named, with the
//! reason, and is never counted as passed; the run's exit is never 0 while one is outstanding.
//!
//! What this runner can execute is what the toolchain can observe. It builds no world: the
//! emulator of LI5 (`quartzite-emu`) executes instructions and scripts loads and stores outside
//! memory, and models no pin, timer, interrupt controller or plant, so no probe event can be
//! observed and no `drive` can be applied. [`execute`] therefore returns `None` for every test
//! today. The seam is the function: a test shape is added there with its semantics stated by a
//! decision, and nothing else changes.

use quartzite_front::{SkipKind, TestRow};
use regolith_diag::{Diagnostic, Span};

use crate::report::Defect;

/// The verdict of a test the runner executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Every expectation held.
    Pass,
    /// An expectation did not hold; the witness in plain words.
    Fail(String),
}

/// The counts of a `qz test` run. A test is in exactly one of the five.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TestTally {
    /// Executed, every expectation held.
    pub passed: usize,
    /// Executed, an expectation did not hold.
    pub failed: usize,
    /// `skip assumed(..)`: not executed, by a counted waiver. Never a pass.
    pub waived: usize,
    /// `skip` without a waiver (`T10101 skip_without_waiver`): not executed.
    pub refused: usize,
    /// Not executed because this toolchain cannot (each one named).
    pub not_executed: usize,
}

impl TestTally {
    /// The tests the runner executed.
    pub fn executed(&self) -> usize {
        self.passed + self.failed
    }

    /// The summary line, printed on stdout.
    pub fn line(&self) -> String {
        format!(
            "tests: executed {} (passed {}, failed {}), waived {}, refused {}, not executed {}",
            self.executed(),
            self.passed,
            self.failed,
            self.waived,
            self.refused,
            self.not_executed
        )
    }

    /// The summary as a JSON object.
    pub fn json(&self) -> String {
        format!(
            "{{\"executed\":{},\"passed\":{},\"failed\":{},\"waived\":{},\"refused\":{},\"not_executed\":{}}}",
            self.executed(),
            self.passed,
            self.failed,
            self.waived,
            self.refused,
            self.not_executed
        )
    }
}

/// What a run of the runner found, to be put on a [`crate::RunOutcome`].
#[derive(Debug, Clone, Default)]
pub struct TestRun {
    /// The counts.
    pub tally: TestTally,
    /// One `T10101` per unwaived skip.
    pub diagnostics: Vec<Diagnostic>,
    /// One defect per test not executed, in source order.
    pub defects: Vec<Defect>,
    /// One line per waived test, on stderr.
    pub waivers: Vec<String>,
}

/// Executes a test and returns its verdict, or `None` when this toolchain cannot execute it.
///
/// No test shape is executable yet: see the module comment.
// frob:tests crates/quartzite/qz/tests/test_runner.rs::a_test_that_cannot_run_is_named_counted_apart_and_exits_3
pub fn execute(_row: &TestRow) -> Option<Verdict> {
    None
}

/// Why `row` is not executed, in plain words: the first reason that applies, then the constructs
/// the test uses that would need a model.
fn why_not(row: &TestRow) -> String {
    let mut s = if row.fixture {
        "an `expects <slug>` refusal fixture is decided by the compiler, and this runner does not \
         compile a test body"
            .to_owned()
    } else if !row.levels.iter().any(|l| l == "sim") {
        format!(
            "its levels are `{}`; a `twin` or `bench` run needs a target emulator with peripherals \
             or a rig, and this toolchain builds neither",
            row.levels.join("`, `")
        )
    } else if row.expects == 0 {
        "it states no `expect`, so there is nothing to run it against".to_owned()
    } else {
        "the `sim` world has no model of the board: the emulator models no pin, timer, interrupt \
         controller or plant, so a probe event cannot be observed and a `drive` cannot be applied"
            .to_owned()
    };
    if !row.uses.is_empty() {
        s = format!("{s}; it uses `{}`", row.uses.join("`, `"));
    }
    s
}

fn span(row: &TestRow) -> Span {
    Span {
        file: row.file.clone(),
        line: row.line,
        col: row.col,
        end_line: row.line,
        end_col: row.col + 4,
    }
}

/// Judges every test. Pure: the same rows give the same run.
///
/// # Panics
/// Never in a build whose registry holds `T10101`.
// frob:tests crates/quartzite/qz/tests/test_runner.rs::a_test_that_cannot_run_is_named_counted_apart_and_exits_3
// frob:tests crates/quartzite/qz/tests/test_runner.rs::an_unwaived_skip_is_t10101_and_a_waived_skip_is_counted_apart
pub fn judge(rows: &[TestRow]) -> TestRun {
    let mut run = TestRun::default();
    for row in rows {
        let at = span(row);
        match row.skip {
            SkipKind::Waived => {
                run.tally.waived += 1;
                run.waivers.push(format!(
                    "qz: waived: {}:{}:{}: test `{}` is not run, by its `skip assumed(..)`; its expiry is not checked by this toolchain",
                    row.file, row.line, row.col, row.name
                ));
            }
            SkipKind::Unwaived => {
                run.tally.refused += 1;
                run.diagnostics.push(
                    Diagnostic::new("T10101".parse().expect("a registered code"))
                        .span(at)
                        .arg("name", row.name.clone()),
                );
            }
            SkipKind::No => match execute(row) {
                Some(Verdict::Pass) => run.tally.passed += 1,
                Some(Verdict::Fail(_)) => run.tally.failed += 1,
                None => {
                    run.tally.not_executed += 1;
                    run.defects.push(Defect::Unsupported {
                        form: format!("test {}", row.name),
                        at: Some(at),
                        what: Some(format!("not executed: {}", why_not(row))),
                    });
                }
            },
        }
    }
    run
}
