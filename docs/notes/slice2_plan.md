# Slice 2 plan: Blinky from `.qz` source through the slice 1 back end
Status: current

Up: [test plan v0](test_plan_v0.md) (this note refines its step B2 for row 49), [agent brief](agent_brief.md).
Ticket ~W8M4QBE. Plan only: no code, no corpus file and no fixture was written, and nothing below was run
except `grimble check` and the spec gates on this ticket's own edits. Decisions of this ticket:
N14-Q241, N14-Q242, N14-Q243, N14-L411 ([DECISIONS.md](../spec/DECISIONS.md)), applied in
[quartzite 29.5](../spec/quartzite/05_build_policy_and_semantics/s29_compiler_pipeline_stages_what_each_ir_feels_like/02_29_5_toolchain_contracts.md)
and [lithos 14.4](../spec/lithos/14_implementation_plan/14_4_interface_contracts.md).

Update (ticket ~HPVA0FK, WP0 and WP-S done): holes O1 to O8 are decided (N14-Q244 to N14-Q251), the sections this
plan skipped were read (N14-Q252, [findings](../spec_review/HPVA0FK/ROWS.md)), and the interfaces of section 5 are
frozen as IC-QZ (N14-L412) and compile as stubs. Where this note and IC-QZ or the stubs differ, they win:
sections 4 (unchecked list), 5, 6 and 8 carry the changes inline.

Update (ticket ~MSXBHS6, WP-Q done): rows 97, 98, 49, 99, 100 green in `crates/quartzite/qz/tests/source.rs`;
row 87 green (stage 2 raises `Q34018 context_resource_not_parameter`, since `Stmt` holds parameters only);
`e2e/baseline` and `e2e/blinky` hold `trace.txt`, accepted by review against N14-Q250 (the review is the head
comment of each `case.toml`). Integration fixes outside `qz`: `lower` asks for `frames:` only where a task runs;
`@rt.boot.entry` calls one function per phase (`@rt.boot.s2`, `.s3`, `.s4`) and the dispatch loop branches to its
next block, so each function stays inside the Thumb `ldr_pc` and `b_cond` reach of `native_thumb` (which still
refuses, by name, a function past them); `Emu::with_space`.

Update (ticket ~G1W6MVX, second review of WP-Q): the five findings WP-Q left open are fixed, each with a decision
row: a gate precedes the first startup sequence of its peripheral in S2 or S3 (N14-Q257; the Blinky trace moves
`FLASHEN` before `art_i_on`; harmless on the G474, whose `FLASHEN` resets set, RM0440 Rev 9 7.4.14); the clock floor
item takes the blocks of its `apply` list (N14-Q258), so `pwr` is a ledger row and rows 97 and 99 check every access
of every run against `Built.taken`; `cache:` is required on a part with a cache (`Q34401`, N14-Q259) and the baseline
writes `cache: none`; the region table offers the stack's region whole with the stack fixed at its stated range
(N14-Q260); row 89 reads the unchecked list from 29.5.5 itself. `Q34018` is raised at stage 3 from `Stmt::BoardPath`
(N14-L416).

## 0. What was read

Read in full: the repo instructions, agent_brief.md, test_plan_v0.md, lithos 14.1, quartzite First programs, quartzite
29 (29.1 to 29.3), the `LIR@1`, interpreter, startup and corpus parts of 29.5 (29.5.1, 29.5.5 to 29.5.7),
IC-LIR, IC-OBJ, IC-TIR (lithos 14.4, 4.10), appendix G.0, `design/toolchain.grmb`, the two example
workspaces' Blinky files, the fixture `conformance/cuprite/_fixtures/pkgs/lib.st/stm32g474.qzf`.
Read in part (the paragraphs cited below): lithos 14.5 (to 14.5.7), quartzite 16.1, 20.0, 24.2, 24.3, 2.6,
lithos 11.2, cuprite 7.17. Read as signatures only: `regolith-syntax`, `qz`, `quartzite-rt`,
`quartzite-emu`. Not read: quartzite 17, 18, 20.1, 20.4, 21, 27; lithos 14.2; cuprite 7.12; `regolith-profile`
(it is the numeric profile of lithos 4.7, not a part profile, and Blinky reads none of it). Every claim
about an unread section is marked "not verified" where it is made.

## 1. Target and exit

Slice 2 of this plan is one row of the test plan, row 49, with what it needs and nothing else:
`examples/blinky/blinky/blinky.qz`, compiled in process for the STM32G474 of `sensor_board` rev b by
stages 0 to 6, then through the slice 1 back end unchanged in shape (`verify_all`, `native_thumb`, `link`,
`verify_image`), gives an image that passes stage 9 and whose runs on the emulator equal the interpreter's
(LI5), from reset and at each context entry.

Exit: rows 72 to 100 of section 7 green; `e2e/blinky` and `e2e/baseline` build from source twice with equal
`LIR@1`, `Obj@1`, annotation and image bytes; `Built.unchecked` is the list section 4 prints and no longer.

Outside the exit: the CLI (`qz` binary, `lithos`, exit codes: B0), `cup` (B1: the board comes in as a carry
file), the ledger join (B3), `esc` (B4), `sim` (slice 3), flash (slice 4). No user diagnostic is a goal of
this slice except the four of rows 81, 84, 87 and 88. The image is not claimed to run on a board: the
emulator models no exception entry, no peripheral and no timing (29.5.1 LI5), so what the exit shows is the
code of each context, the memory they share and the MMIO they touch.

## 2. Findings on the inputs as they stand

| # | Finding | Evidence | Disposition |
|---|---|---|---|
| F1 | `e2e/blinky` does not exist. Slice 1 is recorded green on rows 1 to 35, but step A5's corpus case was never written | `conformance/quartzite/_toolchain/README.md` ("`e2e/blinky` .. is still owed"); `quartzite-emit/tests/stage9.rs:720` ("no e2e case holds a pool row and an ldr_pc") | this plan: `e2e/blinky` is a from-source case (N14-Q243); the back-end coverage A5 owed is package WP-B |
| F2 | The test plan described `e2e/blinky` as "a delay loop with a `bound` row". The language has no busy wait (First programs: "there is no `delay` and no `loop`"; G.0), so stage 6 never writes that unit for `blinky.qz` | test_plan_v0.md step A5 | corrected in test_plan_v0.md by this ticket |
| F3 | `examples/blinky/blinky/blinky.qz` uses three retired spellings: `tick: board.tim6 at 1kHz periodic`, `init: zero(.bss) copy(.data from flash)` and the item `unused pins: input pull_down;` | quartzite 2.6 canonical form table (retired, N14-Q187, N14-Q195); 20.4 and G.0c print `tick: periodic(board.tim6, at: 1kHz)`, `init: [zero(.bss), copy(.data, from: flash)]` | done by ~HPVA0FK (N14-Q251): the two entries rewritten, the `unused pins` item deleted (the board says `unused u2: analog;`) |
| F4 | The firmware facet of the part cannot be compiled into what Blinky reads. The fixture holds two address spaces, `sram1`, `tim2`, `tim6`, `iwdg`, `i2c1`, `usart1`, `adc1` and says of itself that the `runtime` record, `board.reset_cause`, the interrupt table and the IP-block register files are not written "because no section prints the facet form" | `conformance/cuprite/_fixtures/pkgs/lib.st/stm32g474.qzf` header; `conformance/cuprite/DEFECTS.md` D22; First programs ("a reader cannot yet resolve `board.runtime`") | open holes O1 to O3 (section 6), package WP0 |
| F5 | No architecture fact file exists in the tree (`cortex_m4.qzp` is named in 16.1 only) | `find conformance -name '*.qzp'`: four files, none an architecture | O2 |
| F6 | No `board_netlist` carry of `sensor_board` rev b exists and no `cup` can write one | `crates/cuprite/*` are stubs | WP-D writes a sealed fixture carry (as 14.5.2 does for the rotor); B1 replaces it later and row 80 then compares the two |
| F7 | `regolith-syntax` gives a lossless CST and a coarse AST (entries, bodies, `use` headers); entry tails and clauses are not parsed, and `register`/`FrontEnd` are not implemented | `crates/regolith/regolith-syntax/src/lib.rs` head comment | the item readers of the subset live in `quartzite-front` (WP-F2); nothing is added to the kernel crate in this slice |
| F8 | `regolith-tir`, `quartzite-front`, `quartzite-mid` are four-line stubs; `regolith-carry` parses and checks `.lart` | crate sources | WP-S, WP-F*, WP-M* |
| F9 | The emulator refuses `cpsid_i` and `cpsie_i` ("no mask_* shape yet") | `quartzite-emu/src/lib.rs:433`; ROWS.md of ~ST200V7, "Kept open" | O5; section 4 keeps `mask_*` out of the Blinky units |

## 3. The smallest inputs

### 3.1 Source subset

The program, after F3, is seven items. The front end accepts exactly these forms; any other item head, clause,
expression or type is `FrontDefect::Unsupported(<name>)` (section 4), never a silent accept.

| Item | Form accepted | Read as |
|---|---|---|
| `use` | `use cuprite:<board>@<rev>.board_netlist as <alias>;` | one board carry (16.1) |
| `policy` | a record: `..std.policy`, dotted keys, a word, a call `unchecked assumed(because: "..", expires: "..")`, an integer | the resolved policy record; `waivers` counted |
| `runtime` | a record with the keys `tick dispatch budget_timer stack frames init vectors cache idle fpu panic timing`; values: `periodic(<path>, at: <freq>)`, a list of paths and `<path>(<int>)`, `<path>[<hex>..<hex>]`, `<path>.static`, `[zero(.bss), copy(.data, from: flash)]`, words | each value resolved in its key's row of `std.facts@1` (20.4, N14-Q187) |
| `let` | `let <name> = board.reset_cause;` | the reset-cause read is bound (16.2) |
| `task` | `task <name>(<p>: Output) { state <s>: bool = <bool>; <s> = not <s>; <p>.set(<s>); }` | parameters of type `Output`; `state` of type `bool`; statements: assignment, `set` |
| `run` | `run <task>(<path>, ..) every <dur> budget <dur>;` | a periodic instance |
| `supervise` | `supervise root: Watchdog(<path>) every <dur> startup <dur> { leaf <task>; }` | the root and its leaves |

Expressions: a path, a call with positional and named arguments, an index range, a list, a spread, `not`, and the
literals `true false`, decimal and hex integers, strings, and quantities of time and frequency (`500ms`, `20us`,
`1.5s`, `1kHz`). Types: `bool`, `Output`, a duration, a frequency, the two record types. No arithmetic, no
`if`, no `fn`, no `shared`, no error type, no sensor, no take.

### 3.2 Facts (stage 0)

What the build asks of the fact files, by owner layer (16.1). Every value is a FIXTURE VALUE with a `source`
line, as the existing fixture's are; no register address is written in a crate.

| Layer, file | Facts Blinky reads |
|---|---|
| Architecture, `cortex_m4.qzp` | `masking`, `task_level`, `nesting`, `vector_table` geometry, `exception_frame`, the `pend` sequence of the dispatch vector, `fn_addr`, `entry_return` (N14-Q243), `atomic_width`, the idle instruction of `wfi` |
| Part, `stm32g474.qzf` | address spaces; regions `flash` and `sram1` and the image `image.app`; the interrupt table (word index and level field of `tim6`, `tim7`, `pendsv`, `spare(0..3)`); peripherals `tim6`, `tim7`, `iwdg`, the GPIO port of `pa5`, the clock and reset block, the flash interface; `time_source` rows; the caches `art_i`, `art_d`; `reset_cause`; the clock tree with the `run(sysclk: 170MHz)` solution; `mpu_regions`; the `runtime` record `board.runtime` (not read by this program, which writes every entry) |
| IP block, one `.qzp` per block | register layouts and the sequences the generated code runs: basic timer (period, start, clear update), watchdog (start, kick), GPIO (mode, set, clear), clock block (enable a peripheral clock, the oscillator and PLL sequence with its waits), flash interface (latency, caches) |
| std | `std.policy`; the rows of `std.facts@1` for the twelve `runtime` keys and the policy keys of 3.1 |
| Board, `board_netlist.lart` (`BoardNetlist@1`) | part `u2` is `lib.st.stm32g474ceu6`; net `led`: `u2.pa5 as gpio.out`, `push_pull`, active high, `safe(off: low)`; `unused u2: analog`; the `boot` record; no `identity`; power mode `run` with `sysclk: 170MHz` |

Not verified: which of these fields `BoardNetlist@1` already defines (cuprite 7.12 was not read; 7.17 lists
nets, straps, `af`, `boot`, `identity`, `settings`, power modes), and whether `std.policy` is printed (27.5).

### 3.3 What the image holds

From G.0c (the same shape on another part): `runtime: tick, 1 level, monitor, supervision`; taken `tim6`,
`tim7` and their vectors, `pendsv`, `iwdg`, `pa5`. Contexts and generated code:

| Unit | Context | Content |
|---|---|---|
| `startup` | `boot` | what `startup_unit` prints: vector table, reset function (`early`, crt0, `entry`, idle `wait`) |
| `boot` | `boot` | `early`: reset cause read and clear, watchdog re-arm where it runs from reset. `entry`: clock phase, generated startup (unused pins, `led` to its safe level and mode, timers, watchdog start, levels, unmask) |
| `tick` | the tick row | clear the timer flag; count; kick (21.4: a step of the tick row); every 500th entry count one release of `blink` and pend the dispatch vector |
| `dispatch` | the dispatch level | while releases served differ from releases counted: arm the monitor, call the generated entry of `blink`, disarm |
| `blink` | task `blink` | the generated entry function and the body: one `plain` load and store of `on`, one `mmio1` store |
| `expiry`, `panic` | monitor, panic | the monitor's vector and the panic path `reset_after(blackbox)` |

Reading taken here and flagged as O6: 29.3 says the startup unit holds the startup sequence and the runtime
tables; 29.5.5 puts `entry` in another unit. The unit and context names above are this plan's.
Design rule for WP-M3, so that no `mask_raise` is emitted (F9, O5): every runtime word has one writer
(the tick writes `released`, the dispatch level writes `served`), each read and written with one access of
`atomic_width` or less.

## 4. Pipeline: stages, crates, what each does and refuses

| Stage | Crate | Slice 2 content | State today |
|---|---|---|---|
| 0 | `quartzite-front` (`facts`) | compile `.qzp` and `.qzf` to a `FactDb`; the queries of 3.2 | stub |
| 0 | `regolith-carry` | parse and accept the board carry | exists |
| 0 to 2 | `regolith-tir` | `FactBase::load`, `resolve_use`, `resolve_and_type` of IC-TIR for the subset of 3.1 | stub |
| 1 | `regolith-syntax` | `parse`, `lower` as they are | exists |
| 1, 2 | `quartzite-front` (`items`, `check`, `board`) | item readers of 3.1 over the CST; the typed items; `board.<name>` binding | stub |
| 3 | `quartzite-mid` (`graph`) | contexts, levels, taken resources, the release table, the ledger line | stub |
| 4, 5 | `quartzite-mid` (`body`, `rt`) | for this subset: the body's definite assignment is immediate; HAIR is the list of MMIO operations of each sequence and pin operation | stub |
| 6 | `quartzite-mid` (`body`, `rt`) | `LIR@1` units of 3.3; the boot plan | stub |
| 6 | `quartzite-rt` | `startup_unit` with `early` (N14-Q241) | exists, one field short |
| 7 to 9 | `quartzite-native`, `-mc`, `-link`, `-emit` | unchanged contracts; the operations Blinky's units use that no slice 1 case proved (WP-B) | exist |
| driver | `qz` (lib) | `build_program`: orders the above, makes the region table, calls `build_units` | `build_units` exists |
| tests | `quartzite-corpus`, `quartzite-emu` | case forms of N14-Q242 and N14-Q243; entry runs, `wfi` count | exist, forms short |

Two rules hold in every new crate.

1. Refuse, never skip. A construct outside 3.1 or a fact form outside 3.2 is `Unsupported(<name>)`, a tool
   defect of exit class 3, as `BackendDefect::Unsupported` is in slice 1. Rows 79, 83 and 98 test it.
2. Name what was not checked. A check the spec places at a stage this slice implements and that the slice
   does not run is a string in `Graph::unchecked`, carried to `Built.unchecked`; row 89 pins the list, and a
   later package deletes an entry in the commit that implements the check. The list at the exit:
   the twenty names of quartzite 29.5.5 (decision N14-Q252), which is `quartzite_mid::UNCHECKED_SLICE_2`:
   `lock_pins`, `errata`, `electrical`, `clock_solve`, `clock_tolerance`, `effect_latency`, `rta`,
   `alive_bounds`, `kick_window`, `monitor_cover`, `monitor_nesting`, `stack_guard`, `stack_bound`,
   `fpu_setup`, `unbound_vector_trap`, `blackbox`, `startup_time`, `budget_estimate`, `build_report`,
   `ledger_escape`. An image with a non-empty list is not a release input. Sections 17, 18, 20.1, 20.4, 21
   and 27 were read by ~HPVA0FK; row 89 pins this list.

## 5. Interfaces between the stages (frozen as IC-QZ, lithos 14.4, decision N14-L412)

The blocks below are the proposal as planned; the frozen form is the IC-QZ block of lithos 14.4 and the stub
files `crates/quartzite/quartzite-front/src/types.rs`, `crates/quartzite/quartzite-mid/src/types.rs` and
`crates/quartzite/qz/src/source.rs`. Changes against the proposal: the records are written out field by field;
`FactDb` gains `part`, `image`, `vector_words`, `level_value`, `cache`, `reset_cause`, `runtime_default`; `Board`
gains `alias`, `mcu_identity`, `has_identity`; every `Runtime` entry and `Items.runtime` are optional; `Run` gains
`deadline_s`; `Context` gains `dispatched_by`; `Taken.extent` is optional; `build_program` fails with
`ProgramFailure` and `BuildFailure` is unchanged; `ProgramInput.program` is a reference.

`Symbol`, `Span`, `Diagnostic` are `regolith-diag`'s; `Carry` is `regolith-carry`'s; `Tir`, `FactBase` are
IC-TIR's; `LirUnit`, `ForeignSym` IC-LIR's; `Backend`, `McTable`, `RegionTable`, `Linked` IC-OBJ's.

```rust
// quartzite-front: stages 0 to 2. Opens no file.
pub struct File<'a> { pub path: &'a str, pub bytes: &'a [u8] }       // path as a span prints it, workspace-relative
pub enum FrontDefect { Unsupported(String), Internal(String) }       // exit class 3
pub enum FrontFailure { User(Vec<Diagnostic>), Defect(FrontDefect) }

pub struct FactDb { /* private */ }
pub fn compile_facts(files: &[File<'_>]) -> Result<FactDb, FrontFailure>;
impl FactDb {
    pub fn arch(&self) -> &ArchFacts;                                 // masking, task_level, vector_table, exception_frame, entry_return
    pub fn region(&self, name: &Symbol) -> Option<&RegionFact>;       // space, lo, hi, caps
    pub fn vector(&self, source: &Symbol) -> Option<&VectorFact>;     // word index in the table, level register
    pub fn peripheral(&self, name: &Symbol) -> Option<&PeripheralFact>;   // block, base address, time_source rows
    pub fn register(&self, block: &Symbol, reg: &Symbol) -> Option<&RegisterFact>;   // offset, width, access kind, fields
    pub fn sequence(&self, block: &Symbol, name: &Symbol) -> Option<&SequenceFact>;  // ordered register operations and waits
    pub fn clock_plan(&self, sysclk_hz: &Exact) -> Result<&ClockPlan, Vec<Diagnostic>>;   // the solved tree as a sequence list
}

pub struct Board { /* private: the accepted carry joined with the facts of the part it mounts */ }
pub fn bind_board(alias: &Symbol, carry: &Carry, facts: &FactDb) -> Result<Board, FrontFailure>;
impl Board {
    pub fn mcu(&self) -> &Symbol;                                     // the part identity, `lib.st.stm32g474ceu6`
    pub fn pin(&self, net: &Symbol) -> Option<&PinFact>;              // port, bit, role, active level, safe level
    pub fn unused(&self) -> UnusedPins;
    pub fn sysclk_hz(&self, mode: &Symbol) -> Option<Exact>;
}

pub struct Checked { pub program: Symbol, pub tir: Tir, pub items: Items }
pub fn check_program(program: &Symbol, sources: &[File<'_>], board: &Board, facts: &FactDb)
    -> Result<Checked, FrontFailure>;                                 // parse, lower, resolve_and_type, the item readers

pub struct Items { pub policy: Policy, pub runtime: Runtime, pub lets: Vec<Let>, pub tasks: Vec<Task>,
                   pub runs: Vec<Run>, pub root: Option<Root> }       // source order kept in every Vec
pub struct Runtime { pub tick: Option<Tick>, pub dispatch: Vec<Symbol>, pub budget_timer: Option<Symbol>,
                     pub stack: (Symbol, u64, u64), pub frames: Symbol, pub init: Vec<Init>, pub vectors: Symbol,
                     pub cache: Vec<Symbol>, pub idle: IdleMode, pub fpu: Fpu, pub panic: Panic, pub timing: Timing,
                     pub span: Span }
pub struct Tick { pub timer: Symbol, pub hz: Exact }
pub enum Init { Zero { kind: Symbol }, Copy { kind: Symbol, from: Symbol } }
pub struct Task { pub name: Symbol, pub params: Vec<Param>, pub states: Vec<State>, pub body: Vec<Stmt>, pub span: Span }
pub struct Param { pub name: Symbol, pub ty: ParamTy, pub span: Span }      pub enum ParamTy { Output }
pub struct State { pub name: Symbol, pub init: bool, pub span: Span }       // `bool` only in this slice
pub enum Stmt { Assign { state: u32, value: Expr, span: Span }, PinSet { param: u32, value: Expr, span: Span } }
pub enum Expr { Bool(bool), State(u32), Not(Box<Expr>) }
pub struct Run { pub task: Symbol, pub args: Vec<Symbol>, pub every_s: Exact, pub budget_s: Exact, pub span: Span }
pub struct Root { pub watchdog: Symbol, pub every_s: Exact, pub startup_s: Exact, pub leaves: Vec<Symbol>, pub span: Span }
```

```rust
// quartzite-mid: stages 3 to 6. Depends on quartzite-front and quartzite-lir; not on quartzite-rt or quartzite-link.
pub enum MidDefect { Unsupported(String), Internal(String) }         // exit class 3
pub enum MidFailure { User(Vec<Diagnostic>), Defect(MidDefect) }

pub struct Graph { /* private */ }
pub fn context_graph(c: &Checked, board: &Board, facts: &FactDb) -> Result<Graph, MidFailure>;   // stage 3
impl Graph {
    pub fn contexts(&self) -> &[Context];                             // name, kind, level, vector, releases
    pub fn taken(&self) -> &[Taken];                                  // resource, demander, MMIO extent (lo, hi)
    pub fn ledger_line(&self) -> String;                              // `runtime: tick, 1 level, monitor, supervision`
    pub fn unchecked(&self) -> &[&'static str];                       // rule 2 of section 4
}

pub struct BootPlan { pub arch: Symbol, pub space: Symbol, pub vectors: Vec<Option<Symbol>>, pub early: Option<Symbol>,
                      pub init: Vec<Init>, pub entry: Symbol, pub idle: IdleMode }   // qz maps it to IC-OBJ StartupSpec
pub struct Lowered { pub units: Vec<LirUnit>,                         // every unit but `startup`, in unit order (29.5.2)
                     pub foreign: Vec<ForeignSym>, pub boot: BootPlan }
pub fn lower(c: &Checked, g: &Graph, board: &Board, facts: &FactDb) -> Result<Lowered, MidFailure>;   // stages 4 to 6
```

```rust
// qz (lib): the seam from source, beside build_units
pub struct ProgramInput<'a> { pub program: Symbol, pub sources: &'a [File<'a>], pub carries: &'a [File<'a>],
                              pub facts: &'a [File<'a>] }
pub struct Built { pub units: Vec<LirUnit>, pub foreign: Vec<ForeignSym>, pub regions: RegionTable, pub linked: Linked,
                   pub ledger_line: String, pub taken: Vec<(Symbol, u64, u64)>, pub unchecked: Vec<&'static str> }
pub enum BuildFailure { User(Vec<Diagnostic>), Front(FrontDefect), Mid(MidDefect),
                        LirRefused(Vec<Refusal>), Backend(BackendDefect), Link(Vec<Diagnostic>), Stage9(Vec<VerifyDefect>) }
pub fn region_table(c: &Checked, facts: &FactDb) -> Result<RegionTable, BuildFailure>;   // regions, `place`, stack from `runtime`
pub fn build_program(input: &ProgramInput<'_>, backend: &dyn Backend, table: &McTable) -> Result<Built, BuildFailure>;
// compile_facts, parse the carry, bind_board, check_program, context_graph, lower, startup_unit, region_table, build_units
```

Invariants: every function is pure in its arguments (no file, no clock, no environment, no process); equal
inputs give equal outputs byte for byte; `Vec` order is source order or the order a fact file states, never
the spelling of a name (CANON K80 clause 9); a `User` failure holds registered codes only; `units[0]` of
`Built` is `startup`. New crate edges: `quartzite-front` to `regolith-syntax`, `-tir`, `-carry`, `-diag`,
`-num`; `quartzite-mid` to `quartzite-front`, `quartzite-lir`; `qz` to both and to `quartzite-rt`. Not
verified against the 14.2.2 fence (not read): WP-S checks `tools/layer_lint.py` before it lands.

## 6. Spec holes

Fixed by this ticket (rows in DECISIONS.md, text in 29.5 and 14.4):

| Row | Hole | Fix |
|---|---|---|
| N14-Q241 | 24.2 orders startup as entry, crt0, clock, generated startup; N14-Q239's reset function ran the `init` steps first and then called `entry`, so nothing could run before crt0 | `StartupSpec.early: Option<Symbol>`, called before the first `init` step; a `reset` run checks it reads no uninitialised RAM |
| N14-Q242 | a program with `idle: wfi` reaches a loop of `wait` and a jump; no end of LI2 that LI5 admits ever came, so no `e2e` case could run a real startup | rule LI8: `waits = n` ends a run `end idle` at its n-th `wait`; the emulator counts `wfi` |
| N14-Q243 | each context entry is one interpreter run (29.5.1), but `interpret` kept no memory between runs, the emulator started at reset only, and an `e2e` case needed hand-written units | rule LI9 (`LirMemory`, `interpret_in`); `[[then]]` rows with `entry` or `vector`; the emulator's entry run; the from-source `e2e` form with `source.toml` |
| N14-L411 | the frozen IC-LIR and IC-OBJ blocks could not express the three rows | `TraceEnd::Idle`, `InterpWorld::wait` (default `true`), `ScriptWorld::with_waits`, `LirMemory`, `interpret_in`, `StartupSpec.early` |

Decided by ~HPVA0FK (were open; the third column is now the row and where it is applied):

| # | Hole | Blocks; decided |
|---|---|---|
| O1 | the facet forms no section prints: the interrupt table, the `runtime` record, `reset_cause`, an IP-block register file and its `sequence` forms as fact-file text (F4) | WP-D, WP-F0; N14-Q244, 16.1b |
| O2 | the architecture fact file: no `cortex_m4.qzp` exists and `entry_return` (N14-Q243) is a new fact with no row in 16.1 | WP-D, WP-F0; N14-Q245, 16.1b |
| O3 | the content of the G474 facet beyond the fixture: `tim7`, a flash region, `image.app`, `pendsv` and `spare(n)`, the caches, the clock tree, the GPIO and clock blocks. Fixture values, but the set must be stated once | WP-D; N14-Q246, 16.1b |
| O4 | the fields of `BoardNetlist@1` that 3.2 reads, as `.lart` text (not verified whether cuprite 7.12 fixes them) | WP-D, WP-F1; N14-Q247, cuprite 7.12 |
| O5 | the instruction shapes of `mask_raise`, `mask_restore`, `barrier`, `sp_set` (kept open by ~ST200V7). Slice 2 emits none (3.3); a row must either give the shapes or say that a unit holding one is `MidDefect::Unsupported` until it does | WP-M3; N14-Q248, 29.5.5: no shape, `MidDefect::Unsupported` |
| O6 | which unit holds the generated startup and the runtime tables (29.3 against 29.5.5), and the names of the generated units, contexts and `@` symbols | WP-M3; N14-Q249, 29.5.5: units `rt.*`, `ctx.<name>` |
| O7 | the order of the generated startup's accesses where 24.2 names a set and no order (pin init), which decides whether `trace.txt` is derivable or accepted (29.5.7, from-source case) | WP-M3, row 99; N14-Q250, 29.5.5: a total order, trace derivable |
| O8 | the code a retired `runtime` spelling gets (lithos 3.A fix-it rows were not read) | WP-F2; N14-Q251: `R10214 spelling_retired`, a stage 1 error |

The unit and context names of 3.3 are replaced by those of N14-Q249: `rt.boot`, `rt.expiry`, `rt.tick`,
`rt.dispatch.0`, `ctx.blink`, `rt.panic`. Fixture homes (N14-Q246, N14-Q247): `conformance/quartzite/_fixtures/g4/`
and `conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart`.

## 7. Test rows, red before green

Numbers continue the test plan (71 rows). State of every row: `new`. A row's corpus and test are written and
seen failing before its code (14.3 T23 done line). "Red needs" names what must exist for the test to compile.

### C. Contract amendments (N14-Q241 to N14-Q243)
Corpus owed: `interp/end_idle/`, `interp/then_counter/`, `interp/startup_early/`,
`interp/startup_early_reads_bss/`, `e2e/then_counter/` (hand-written units: a `wait` idle loop, one handler
that counts in a `data` word and stores it through `mmio1`, entered by `vector`).

| # | Selector | Rule |
|---|---|---|
| 72 | `crates/quartzite/quartzite-lir/tests/interp.rs::a_run_with_waits_ends_idle_at_the_nth_wait` | LI8 |
| 73 | `crates/quartzite/quartzite-lir/tests/interp.rs::entry_runs_share_memory_and_nothing_else` | LI9 |
| 74 | `crates/quartzite/quartzite-rt/tests/startup.rs::the_early_phase_runs_before_the_first_init_step` | N14-Q241, LI6 |
| 75 | `crates/quartzite/quartzite-rt/tests/startup.rs::without_early_the_unit_is_the_slice_1_unit` | N14-Q241 |
| 76 | `crates/quartzite/quartzite-corpus/tests/forms.rs::case_toml_reads_waits_then_and_source_strictly` | 29.5.7 |
| 77 | `crates/quartzite/quartzite-native/tests/conform.rs::entry_runs_on_the_image_equal_the_interpreter` | LI5, LI9 |

Rows 20, 29 and 32 read every `e2e` case, so they cover `e2e/then_counter` once their harness reads the new forms.

### B. Back-end coverage owed by A5
Corpus owed: `e2e/ops_pool/`, `e2e/ops_branch/`, `e2e/ops_frame/` (hand-written units: a literal pool and
`ldr_pc`; `icmp`, `br`, block parameters, a bounded loop; a call that needs a frame; `and`, `or`, `add`,
`sub`). Rows 20, 29, 32 and 34 run them; the stage 9 note at `stage9.rs:720` is retired.

| # | Selector | Rule |
|---|---|---|
| 78 | `crates/quartzite/quartzite-emit/tests/stage9.rs::a_pool_load_outside_its_pool_is_an3` | AN3 |

### F. Stages 0 to 2
Corpus owed: the fixtures of WP-D; `conformance/quartzite/_toolchain/src/unsupported/*.qz` and
`facts_unsupported/*`, one file per refused form, each named for the form.

| # | Selector | Asserts |
|---|---|---|
| 79 | `crates/quartzite/quartzite-front/tests/facts.rs::a_fact_form_outside_the_subset_is_unsupported_naming_it` | rule 1 |
| 80 | `crates/quartzite/quartzite-front/tests/facts.rs::the_g4_fact_files_answer_the_blinky_queries` | each query of 3.2 against the value the fixture file states |
| 81 | `crates/quartzite/quartzite-front/tests/board.rs::a_carry_that_fails_acceptance_is_refused_with_its_kernel_code` | `R008xx` from `regolith-carry`, before stage 1 |
| 82 | `crates/quartzite/quartzite-front/tests/board.rs::board_led_binds_to_its_pin_polarity_and_safe_level` | 16.1, 5.1 |
| 83 | `crates/quartzite/quartzite-front/tests/items.rs::each_form_outside_the_subset_is_unsupported_naming_it` | rule 1 |
| 84 | `crates/quartzite/quartzite-front/tests/items.rs::an_unknown_board_name_is_r20201` | `R20201 name_unresolved` |
| 85 | `crates/quartzite/quartzite-front/tests/items.rs::blinky_reads_to_its_typed_items` | the `Items` value of 3.1, field by field |

Row 46 of the test plan (`qz/tests/front.rs::binds_board_and_regmap_carries`) stays a B2 row of `esc`: Blinky
reads no regmap.

### M. Stages 3 to 6

| # | Selector | Asserts |
|---|---|---|
| 86 | `crates/quartzite/quartzite-mid/tests/graph.rs::blinky_graph_has_its_contexts_levels_and_taken_resources` | 3.3; `ledger_line` of G.0c |
| 87 | `crates/quartzite/quartzite-mid/tests/graph.rs::a_task_that_names_board_directly_is_q34018` | `Q34018 context_resource_not_parameter` |
| 88 | `crates/quartzite/quartzite-mid/tests/graph.rs::a_missing_runtime_entry_is_q34401` | `Q34401 runtime_entry_missing`, one per entry |
| 89 | `crates/quartzite/quartzite-mid/tests/graph.rs::the_unchecked_list_is_exactly_this` | rule 2 |
| 90 | `crates/quartzite/quartzite-mid/tests/body.rs::two_releases_of_blink_store_on_then_off` | interpreter, two entry runs on one `LirMemory`: one `mmio1` store each, the set then the clear operation of the pin's fact |
| 91 | `crates/quartzite/quartzite-mid/tests/body.rs::every_body_instruction_has_a_source_span` | LV7, 29.1 |
| 92 | `crates/quartzite/quartzite-mid/tests/runtime.rs::the_boot_plan_names_every_bound_vector_and_no_other` | 29.5.5 |
| 93 | `crates/quartzite/quartzite-mid/tests/runtime.rs::the_early_phase_reads_no_uninitialised_ram` | N14-Q241, a `reset` run |
| 94 | `crates/quartzite/quartzite-mid/tests/runtime.rs::five_hundred_tick_entries_release_blink_once` | interpreter, `[[then]]`-style runs: 499 entries pend nothing, the 500th stores the `pend` sequence |
| 95 | `crates/quartzite/quartzite-mid/tests/units.rs::every_unit_of_blinky_passes_verify_all_and_holds_no_mask_or_float` | LV1 to LV15; 3.3 design rule |
| 96 | `crates/quartzite/quartzite-mid/tests/units.rs::two_lowerings_give_equal_lir_text` | 29.3 |

### Q. The build from source
Corpus owed: `e2e/baseline/` (a program with `use`, `policy`, `runtime { stack, init, vectors, idle, panic }`,
`let cause` and no context: the baseline image of 20.0) and `e2e/blinky/`, each `source.toml`, `case.toml`
(`waits = 1`; for Blinky `[[then]]` rows by `vector`: 500 tick entries, one dispatch entry, twice) and, after
row 99, `trace.txt`.

| # | Selector | Asserts |
|---|---|---|
| 97 | `crates/quartzite/qz/tests/source.rs::the_baseline_program_builds_to_a_verified_image` | first integration of the source path; written first |
| 98 | `crates/quartzite/qz/tests/source.rs::a_front_or_mid_unsupported_is_a_tool_defect_never_a_user_diagnostic` | rule 1 at the seam |
| 49 | `crates/quartzite/qz/tests/source.rs::blinky_builds_to_a_verified_image` | stage 9 passes; LI5 on the reset run and every entry run; two builds byte equal. The selector moved from `build.rs` (model edit made in this ticket) |
| 99 | `crates/quartzite/qz/tests/source.rs::blinky_drives_the_led_once_per_500_ticks_and_touches_nothing_outside_its_ledger` | the two `mmio1` stores of row 90 appear once per 500 tick entries; every access address lies in a `Built.taken` extent |
| 100 | `crates/quartzite/qz/tests/source.rs::blinky_trace_equals_the_accepted_trace` | `trace.txt`, accepted by review once 49 and 99 are green (29.5.7; O7) |

Counts: 30 rows (72 to 100 and 49), all `new`; 5 crates gain their first test file.

## 8. Work packages

Each package is one frob ticket with the scope given; scopes are disjoint, so packages of one wave run in
parallel. A package with a red and a green half is two dispatches on one ticket, tests first. "After" is a
landed ticket.

| WP | Content | Scope | After | Rows |
|---|---|---|---|---|
| WP0 | DONE (~HPVA0FK). spec rows for O1 to O8 (design); findings in `docs/spec_review/<id>/` | `docs/spec/**`, `docs/spec_review/**` | -- | -- |
| WP-S | DONE (~HPVA0FK, with WP0; compile and `tests/freeze.rs` only). stub crates with the signatures of section 5 as `todo!()`, module files for every later package, `Cargo.toml` edges, the IC-QZ block in lithos 14.4 with its row, `layer_lint` | `crates/quartzite/quartzite-front/**`, `crates/quartzite/quartzite-mid/**`, `crates/regolith/regolith-tir/**`, `crates/quartzite/qz/src/**`, `crates/quartzite/qz/Cargo.toml`, `Cargo.*`; after WP0: `docs/spec/lithos/14_implementation_plan/14_4_interface_contracts.md`, `docs/spec/DECISIONS.md` | WP0 | compile only |
| WP-C | N14-L411 in code: `quartzite-lir` (`Idle`, `wait`, `LirMemory`, `interpret_in`), `quartzite-rt` (`early`), `quartzite-emu` (machine kept between runs, entry run, `wfi` count), `quartzite-corpus` (forms), the harness of the `e2e` tests | `crates/quartzite/quartzite-{lir,rt,emu,corpus}/**`, `crates/quartzite/quartzite-native/tests/conform.rs`, `crates/quartzite/qz/tests/build.rs`, `conformance/quartzite/_toolchain/interp/**`, `conformance/quartzite/_toolchain/e2e/then_counter/**`, `conformance/quartzite/_toolchain/README.md` | -- | 72 to 77 |
| WP-B | back-end coverage A5 owed | `crates/quartzite/quartzite-{native,mc,link,emit,obj}/src/**`, `crates/quartzite/quartzite-emit/tests/**`, `conformance/quartzite/_toolchain/e2e/ops_*/**`, `conformance/quartzite/_toolchain/mc/**` | -- | 78; 20, 29, 32, 34 on the new cases |
| WP-D | fixtures and sources: the fact files, the sealed board carry, `blinky.qz` in canonical form (F3), the baseline program, the two from-source cases without traces, the refused-form files | `conformance/quartzite/_fixtures/**`, `conformance/quartzite/_toolchain/src/**`, `conformance/quartzite/_toolchain/e2e/blinky/**`, `conformance/quartzite/_toolchain/e2e/baseline/**`, `examples/blinky/**` | WP0 | inputs of 79 to 100 |
| WP-F0 | fact compiler | `crates/quartzite/quartzite-front/src/facts/**`, `crates/quartzite/quartzite-front/tests/facts.rs` | WP-S, WP-D | 79, 80 |
| WP-F1 | carry acceptance into `FactBase`, `resolve_use`, `bind_board` | `crates/regolith/regolith-tir/**`, `crates/quartzite/quartzite-front/src/board/**`, `crates/quartzite/quartzite-front/tests/board.rs` | WP-S, WP-D | 81, 82 |
| WP-F2 | item readers, typing of the subset, `check_program` | `crates/quartzite/quartzite-front/src/items/**`, `crates/quartzite/quartzite-front/src/check/**`, `crates/quartzite/quartzite-front/tests/items.rs` | WP-S, WP-D | 83 to 85 |
| WP-M1 | context graph, ledger line, unchecked list | `crates/quartzite/quartzite-mid/src/graph/**`, `crates/quartzite/quartzite-mid/tests/graph.rs` | WP-S, WP-D | 86 to 89 |
| WP-M2 | task body to `LIR@1` | `crates/quartzite/quartzite-mid/src/body/**`, `crates/quartzite/quartzite-mid/tests/body.rs` | WP-S, WP-C | 90, 91 |
| WP-M3 | generated units: boot phases, tick, dispatch, monitor, supervision, panic; the boot plan; `lower` | `crates/quartzite/quartzite-mid/src/rt/**`, `crates/quartzite/quartzite-mid/src/lower.rs`, `crates/quartzite/quartzite-mid/tests/runtime.rs`, `crates/quartzite/quartzite-mid/tests/units.rs` | WP-S, WP-C, WP0 (O5 to O7) | 92 to 96 |
| WP-Q | `region_table`, `build_program`, the source tests; then the accepted trace and the integration review | `crates/quartzite/qz/src/**`, `crates/quartzite/qz/tests/source.rs`, `crates/quartzite/qz/Cargo.toml` | WP-S; green after every package above | 97, 98, 49, 99, 100 |

WP-F1 owns `regolith-tir` whole and WP-F2 calls it through IC-TIR; WP-F2's red tests compile against WP-S's
stubs. `quartzite-front/src/lib.rs` and `quartzite-mid/src/lib.rs` hold `mod` lines and re-exports only, are
written by WP-S and are edited by no later package (a signature change is an IC bump on its own ticket).
WP-S hands `qz/src/**` and `qz/Cargo.toml` to WP-Q when it lands; the two never hold a lease together.

Waves, after ~HPVA0FK landed WP0 and WP-S: (1) WP-C, WP-B, WP-D together. (2) WP-F0, WP-F1, WP-F2, WP-M1, WP-M2,
WP-M3 red halves together (WP-F0, F1, F2, M1 need WP-D; WP-M2, M3 need WP-C), then green halves together.
(3) WP-Q. Ten tickets left; at most six in flight. WP-D no longer edits `blinky.qz` unless a later row needs it,
and `examples/blinky/**` stays in its scope.

## 9. Model changes made by this ticket

- `design/toolchain.grmb`: node `front` (`quartzite-front`, stages 0 to 2); flows `request_driver_to_front`,
  `program_front_to_mid`, `regions_front_to_link`, `plan_mid_to_rt`; claims that no later stage hands data
  back to `front` and that `front` hands nothing to `mc`; `mid` is built in slice 2 for Blinky; `lir` lists
  LI8 and LI9.
- `design/usecases/quartzite.grmb`: step `system.checks_source` (in `toolchain.front`) at the head of the
  `ok` path of `build_the_esc_image` and `build_the_release_image`. The Blinky selector is not on the scenario:
  a selector in a file that does not exist turns its PLAN005 from unresolved to an error; `r_source_build` holds it.
- `design/requirements.grmb`: `r_source_build` (new; rows 97, 98, 49, 99, 100); `r_slice_image` keeps the
  slice image and cites the moved Blinky selector; `c_t21_qz_front` rows 79 to 85; `c_t22_qz_mid` rows 86 to
  96; `c_t22_lir` rows 72, 73; `c_t23_rt` rows 74, 75; `c_t23_native` row 77; `c_t23_emit` row 78.

## 10. Not verified

- No fence of the spec edits was parsed by a tool; the new `case.toml` keys and the `source.toml` form were
  checked by reading only. `0xfffffff9` as the Thumb `entry_return` value rests on memory of the Arm manual.
- That a function compiled by `native_thumb` returns correctly when entered with `entry_return` in the link
  register (its epilogue must load the program counter from the saved link register and nothing else).
- Sections 17, 18, 20.1, 20.4, 21.4 and 27.5 of quartzite were read in full by ~HPVA0FK, and 20.0 in the parts
  cited; 21.1, 21.3 and 27.1 to 27.4 were not read in full (no lock, sleep mode, RTA or budget report is built in
  this slice; each is a name of the unchecked list). See [findings](../spec_review/HPVA0FK/ROWS.md).
- The handoff gate scripts (`_work/`) were not run.
