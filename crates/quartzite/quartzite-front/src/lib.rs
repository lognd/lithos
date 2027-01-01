//! `quartzite-front` (layer L6): quartzite stages 0 to 2. The fact-file compiler, the board binding,
//! the item readers and typing of a program (lithos 14.4 IC-QZ; quartzite 16.1b, 29.1).
//!
//! Frozen by ticket ~HPVA0FK (decision N14-L412) and implemented by the slice 2 packages. This
//! file holds `mod` lines and re-exports only; the frozen types are in `types.rs`. A signature
//! change is an IC bump on its own ticket (14.4.2 item 3).
//!
//! Every function is pure in its arguments: no file, clock, environment or process. A construct
//! of a program source outside the slice subset is [`FrontDefect::UnsupportedAt`], with its file,
//! line, column and a plain-words sentence (N14-L417); a fact form is
//! [`FrontDefect::Unsupported`]. Never a silent accept.

pub mod board;
pub mod check;
pub mod facts;
pub mod items;
pub mod ops;
pub mod outcome;
mod testnames;
mod testplan;
mod types;

pub use board::{
    Board, ChainBand, ChainMap, ChainTransfer, I2cBus, Identity, SenseChain, bind_board,
};
pub use check::{check_program, check_program_under};
pub use facts::{FactDb, compile_facts};
pub use testnames::check_test_names;
pub use testplan::{SkipKind, TestRow, read_tests};
pub use types::{
    Access, AdcMode, AdcTake, AggState, ArchFacts, Band, BenchScope, BinOp, BodyBound, BodyField,
    BodySite, CacheFact, Ceilings, Checked, ClockPlan, CmpOp, ConstItem, ConstVal, CountTake,
    DeadSegment, DeadTimeFact, DeclTy, DivMode, DivideFact, Expr, FieldFact, FieldRef, File, FnIr,
    FnItem, FnNode, FnOp, FnRound, FnSummary, Fpu, FrontDefect, FrontFailure, GeneratorFact,
    Handler, I2cTake, IdleMode, ImageFact, Init, IrParam, Items, Kernel, KernelClock, LayoutField,
    LayoutItem, Let, LetValue, Local, Masking, Num, OutcomeArm, OutcomeArmKind, Panic, Param,
    ParamTy, PeripheralFact, PinFact, PinRole, Policy, PolicyEntry, PolicyValue, Progress, Pwm3,
    PwmCap, PwmChannel, PwmPin, PwmTake, RangeMode, Ratio, Refusal, RegionFact, RegisterFact,
    Require, ResetCauseFact, ResultFact, Retire, RevisionId, Rich, RichTy, Root, Round, RouteFact,
    Run, RunArg, Runtime, SampleFact, SenseTake, SeqRef, SeqStep, SeqTarget, SeqValue,
    SequenceFact, SharedItem, SpiBus, SpiTake, State, Stmt, Task, TaskLevel, Term, TermKind,
    TermSource, Tick, TimeCap, Timing, TimingFact, Ty, UartParity, UnmodelledSet, UnusedMode,
    UsartTake, Variant, VectorFact, WatchdogStart,
};
