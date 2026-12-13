# Quartzite in plain words
Status: current

For the owner, from the normative spec only (`docs/spec/quartzite/`, edition 0.1; "s14.2" points
into it). Not normative; where this note and the spec differ, the spec wins.

## 1. What it is for

Quartzite is the firmware language of the lithos family: you write the program that runs on a
microcontroller (MCU) on a board that cuprite (the board language) describes. The compiler `qz`
turns `.qz` sources into a checked binary, a simulation image and a build report (README, s29).

The goal (s0.1) is to make the failures that hurt firmware -- races between interrupt and task
code, missed deadlines, wrong units, hardware left in an unknown state, a hung bus -- into compile
errors. The spec's promise: under its listed assumptions (s39) and outside its listed exclusions
(s31), every runtime failure is (1) unrepresentable (no value holds it: 17 in a 4-bit int), (2)
a compile error with a code and fix, (3) a typed outcome the program must handle (error or
"none", s15.5, s23), or (4) a written, counted waiver with `because:` and `expires:`.

There are no warnings: a thing is an error, allowed, or reported (rule 8). The target reader is a
C firmware engineer; facts C keeps in comments (`/* in us */`, `/* call with IRQs off */`) become
types, and facts the datasheet or board already knows (clock trees, pin functions, reset values)
are read from the board and part profiles instead of typed in (rule 6).

Words used below:
- **board carry**: the file cuprite produces describing nets, parts, rails and pins; a program
  imports it with `use cuprite:<board>@<rev>.board_netlist as board;` (s16.1).
- **profile** (`.qzp`): the datasheet facts of one part, compiled once (s16.1, s29.2).
- **context**: something the CPU runs -- a task, an interrupt handler, background or idle (s20.0).
- **budget**: the declared worst-case run time of one release of a context (s21.3).
- **RTA** (response-time analysis): the schedulability proof that every context meets its deadline.
- **waiver**: a counted, dated exception, listed in the build report (s27.4).
- **carry**: a hashed file passed between tools (a board, a solver result, a test result; s27.6).

## 2. A small complete program

Based on G.0c (the `std.policy` blink, app G), with a matrix function and a host test added.

```quartzite
use cuprite:blinky@r1.board_netlist as board;              // board carry (s16.1); G.0 fixture
policy { ..std.policy, task.deadline: period, startup.identity: check }   // named opinions (s27.5)
runtime { tick: board.tim14 at 1kHz periodic, dispatch: [board.spare(0)], budget_timer: board.tim16,
          stack: board.sram[0x0E00..0x1000], frames: board.sram.static, init: zero(.bss),
          idle: wfi, panic: reset_after(blackbox), timing: measured }   // rule 14, s20.0
unused pins: input pull_down;                               // s16.2
let cause = board.reset_cause;                              // reset cause consumed (s16.2)

const k: mat<1, 2, f32, rows: [V], cols: [rad, rad/s]> = [[3.2[V/rad], 0.4[V*s/rad]]];  // GUESS (a)
pure fn control(x: vec<2, f32, units: [rad, rad/s]>) -> vec<1, f32, units: [V]> {  // s14.2, s15.1
    -(k * x)                                                // unit check: cols(k) == units(x)
}

task blink(led: Output<PA5>) { state on: bool = false; on = not on; led.set(on); }  // s10.2, s5
run blink(board.led) every 500ms budget 20us;               // period, budget; priority derived (s20.1)
supervise root: Watchdog(board.iwdg) every 250ms startup 100ms { leaf blink; }  // rule 20, s21.4

test control_pushes_back runs [sim] {                       // s28.3; s36.8 test form
    seed 0x5EED_0001;                                       // R26612 seed_missing otherwise (s36.8)
    let u = control([0.1rad, 0[rad/s]]);                    // GUESS (b)
    expect pushes_back: u[0] < 0V;                          // GUESS (c)
}
```

Guesses, marked because the spec does not spell them:
- (a) No spec example writes a matrix literal whose entries carry units. s14.2 gives unitless
  literals (`[[1, 2], [3, 4]]`) and unit annotations on types; s2.3 allows `0.8[V/A]` on a scalar
  (used in G.1). Combining them is my inference.
- (b) Same for a `vec` literal with mixed units.
- (c) Indexing `u[0]` on a `vec` and comparing an `f32` quantity with `0V` follow s14.2 and s10.1,
  but no example does exactly this.
- `control` is called from no context, so per s29.2 it is not emitted; it serves the test only.

The compiler derives the task's priority, the watchdog kick (a written kick is
`Q34304 wdt_manual_kick`), the LED's safe start level from the board, and the RTA row for `blink`.

## 3. Main constructs

- **Items** (s2.4): `let const var static shared fn pure fn const fn anytime fn interrupt fn task
  layout register group enum flags error unit sequence sensor run use runtime budget policy
  variant supervise test`. Only 18 words are reserved everywhere (`and or not in before after
  implies true false none auto use let const orelse try else within`); about 280 others are
  keywords only in a fixed position ("clause words").
- **Program-level blocks**: `runtime { }` names every hardware resource generated code may take
  (tick timer, dispatch vectors, stack, idle instruction, panic policy); nothing is implicit
  (rule 14, s20.0). `policy { }` names every default the language would otherwise invent (rule 17,
  s27.5). `budget { }` caps flash, RAM, stack, integer width, softfloat calls (s27.1).
- **Contexts** (s20): a `task` is a stackless coroutine started by a `run` line
  (`run t(args) every 1ms deadline 1ms budget 300us on_fault restart(..)`); an `interrupt fn` is
  bound by an arrow (`board.usart1.rxne -> on_rx(rx, q) budget 2us;`). Every hardware resource a
  context touches is a parameter (rule 11), which makes tasks unit-testable with fakes (s28.3).
- **Shared data and supervision** (s21): `shared x: T = v;` touched only inside `lock x { }`;
  one `supervise root: Watchdog(..) { leaf .. }` per program; the kick is derived.
- **Errors** (s15.5, s23): `T!E` (value or error from set E), `?T` (value or none), `?T!E` (both,
  flat). `try` propagates, `orelse` handles; a task's escaping error goes to the run line's
  `on_error`. Panics are a finite counted set (s23.2).
- **Sensors and hardware** (s5, s12, s17-s19, s22): `sensor` declarations whose `read()` returns
  a bounded value or an error; typed pins with polarity; single-owner handles via `take`; PWM,
  ADC and DMA; `A -> B` typed arrows for hardware-wired flow; register `sequence`s.
- **Claims** (s35): `require name: pred;` (compile-time proof), `progress name: on obs within d`,
  `unmodelled` term sets and `variant release within(eps)`: the named list of what the build
  cannot see, printed with how each will be retired (by proof, emulation, or bench test).

## 4. Type system

- **Integers are intervals** (s3.1): `int<0..=1000>`; `u8`, `i16` are aliases. `+ - *` are exact
  and never wrap; the result type is the interval of possible results. Narrowing needs a mode:
  `x.to(T, .sat | .trap | .wrap)`. Bare `/` on integers is refused; division is a family
  (`/_` floor, `/^` ceil, `/~` nearest, `/!` exact, `.divmod`). A divisor whose interval holds 0 is
  `Q45301 divisor_may_be_zero`. `if`/`match` narrow intervals (refinement).
- **Store modes** (rule 13, s10.2): how a binding accepts a value, written after its type:
  `sat`, `trap`, `hyst(..)`, `debounce(..)`, `ema`, `median`, `mean`, `kalman`, `madgwick`,
  `filter(H)`. Stateful ones need `state` (survives releases), not `var` (per release).
- **Quantities** (s7): `mV<u16>`, `degC<fixed<i16, 4>>`, `[rad/s]<f32>`; the representation is
  always written (bare `Hz` is `R20102 kind_ambiguous_type`). Dimension and kind mismatches,
  missing units on literals, rpm vs rad/s, and `dBm + dBm` are errors. Absolute vs delta: two
  absolutes (`degC`, `Instant`, `rot3`) cannot be added; difference is a delta.
- **Uncertainty is a type** (s10.1): `mV<u16> +/- 40mV`. Comparing such a value to a threshold
  is three-valued (`below | inside | above`); using it as `bool` is refused. `hyst` collapses it.
- **Fixed point and floats** (s8, s9): `fixed<i16, 11>` with named rounding; `f32` with a
  tracked error bound `.ferr`, no `==`, and NaN checks before it reaches controller state.
- **Bits, logic, time** (s2.0, s4, s13): `bool` is not an integer; `and or not` and `& | ^ ~`
  never mix; `Instant`/`Ticks` with `before`/`after` for wrapping counters.
- **Effects** (s15.1): the compiler infers per function whether it may wait, spin, trap, touch
  MMIO, keep state, use the FPU; contexts forbid some (no waiting in an interrupt).

## 5. Matrix maths

From s14 (v0 except where noted):
- `[N]T` is storage; `vec<N, T>`, `rowvec<N, T>`, `mat<R, C, T>` are the algebra types. Shapes are
  compile-time constants (variable shapes: v1, s31.1.26). No heap.
- Structured types `diag sym spd tri_lo tri_up orth` with closure rules (`sym + sym` is `sym`).
  Moving up the lattice needs a word: `.sym()` or the checked `try A.to_spd()`; a bare store of a
  `mat` into an `spd` is `Q25708 matrix_structure_word_missing`.
- Factorizations `chol ldl lu qr`; the only way to divide by a matrix is `F.solve(b)` or
  `F.inverse()` on a factorization. `A.inverse()` on a plain `mat` does not exist.
- Operators: `+ -` same shape, `*` matrix product with shape check (`R25705 shape_mismatch`),
  `.*` `./` element-wise, `dot cross outer norm trace`. No broadcasting (`Q25706 shape_broadcast`).
- **Units per row and column** (Hart's convention): entry unit is `rows[i] / cols[j]`; `A * x`
  type-checks only when `cols(A) == units(x)`. A Kalman gain types as `rows: units(x), cols:
  units(z)`, which catches degrees mixed with radians.
- Lie groups (v0.5, s14.3): `rot2 rot3 pose2 pose3 sphere` as absolutes with tangents
  `so2 so3 se2 se3` as deltas; `R + w` is right-plus; `g + g` is an error. `rot2<u16>.wind(k)`
  gives an electrical angle that cannot be passed where a mechanical one is expected.

## 6. Control systems (s34, s40)

- `tf<s>` (continuous), `tf<z, ts: d>` (discrete), `ss<N, M, P>` (state space) are compile-time
  types with interval coefficients and units. Mixing `s` and `z` is `Q26001 lti_domain_mixed`.
- Discretization always names its method (`.zoh .foh .tustin(prewarp:) .matched(dc_correct:)
  .backward_euler .forward_euler`); none has a default.
- `filter(H)` store mode realizes a transfer function in a `state`, with written realization,
  rounding, saturation and output timing; the compiler checks quantized stability, overflow and
  accumulator width (s34.3).
- Certificates (s34.4) prove stability and margins over parameter boxes from `require` claims.
- `std.control.pid`, `limiter`, `rate_limit`, `Saturating<T>` are the run-time library. Solvers
  (`lqr`, `lqe`, `invariant_set`) are never run by the compiler: `const k = derived ...` reads a
  locked result file and re-checks it (s27.6; producers are v0.5).

## 7. Simulation and testing (s28, s36.8)

- **Levels**: `proof` (the compiler), `sim` (host, SIL), `twin` (instruction-level emulator or
  the real MCU with a host plant, PIL), `bench` (real board, with a simulated plant rig in v0.5
  or the real article). Each level closes only certain open terms; a test result is evidence,
  never proof (`R26611 evidence_below_proved`).
- **Host tests** (s28.3): `test name runs [sim] { .. expect name: pred; }` with strict fakes for
  buses (`fake.i2c(strict, clock) { expect write(..) -> ack; .. }`).
- **Scenarios** (s36.8): `world` (latent environment, e.g. ambient temperature as a noise
  process), `bind` (sensor = transducer of the world, noise model required), `fault` statements
  (NACK, stuck line, brownout), temporal `expect` (`eventually .. within`). Every run is seeded;
  a verdict that changes on rerun is a tool defect, never "flaky".
- **Bring-up plan** (s28.4): `test bringup for board { step .. needs [..] { } }`, plus a default
  plan derived from the resource graph, run on the bench in dependency order.
- lithos-sim is a separate product; quartzite emits `sim_image` and `sim_obligations` (error
  arms, fault classes and mode edges the tests must reach).

## 8. What the compiler checks and produces

Pipeline (s29.1): stage 0 fact database (profiles, board carry; clock and pin solving,
electrical checks), 1 parse, 2 types/units/intervals/store modes/LTI, 3 context graph (effects,
priorities, RTA, data age, watchdog coverage, commit coherence), 4 ownership and refinement
(linearity, divide-by-zero, panic count), 5 hardware access ops, 6 low-level IR, 7 C emission,
8 link, 9 binary verifier (frame sizes, stack bound, sequence windows). Codes carry the stage as
their first digit (`Q3xxxx` is stage 3); kernel codes start `R`.

Outputs: a C99 translation unit per context compiled with a pinned `gcc`, the linked image,
startup code and vector table, a `#line` debug map back to `.qz`, the build report (runtime
ledger of every taken resource, derived priorities, RTA table, waivers by id, panic sites, the
release-relation terms), `sim_image`, `sim_obligations`, `LoweringManifest@1`, and proof records
(`Proof@1`). Builds are deterministic per host platform (s29.3).

## 9. Toolchain 0.1 vs later

Toolchain 0.1 ships quartzite tier v0 (s0.5; lithos 1.4), single-core Cortex-M (STM32G4 slice):
the whole core language, quantities, fixed and float, every store mode, sensors on ADC, timer
count and I2C, time, handles/DMA/PWM/ADC takes, contexts with derived priorities, locks, RTA,
supervision, arrows, errors, placement and stack bound, persistent storage, budgets/policy/
waivers, `vec`/`mat`, LTI types, `std.control`, claims and `variant release within(..)`. Every
target is `timing: measured`: budgets are declared and measured, never statically proved.
Only the `sim`/`host` test rung runs in 0.1; `twin` and `bench` parse and type but run from
toolchain 0.2. An 8-bit AVR subset with one dispatch level is allowed.

v0.5: `$` pipelines and general lambdas, SPI parts and sensor sharing, Lie groups, the circuit
model, foreign C (`extern "C"`, toolchain 0.3), producers (`lqr`, `invariant_set`), derived
linearization, static WCET on Cortex-M0+/M3/M4, HIL rig backend, `model` form, storage migration.
v1: multi-core, kernel and systems profiles, M7 timing model, LLVM backend, deadlines longer
than periods, variable matrix shapes, tiny no-interrupt architectures (s31.1).

## 10. Undefined, contradictory or hard to use

Contradictions:
1. **Certificate tiers disagree.** s0.5 puts certificates 1, 2 and 8 in v0 and 3-7, 9, 10 in v1;
   s34.0 puts 1-4, 6, 7, 9 in v0 and 5, 8, 10 in v0.5; s34.5 says its `cl_stable`/`cl_margin`
   claims (certificates 2-4, 6, 7) are v0. Certificate 8 needs a `P` that s34.0 says only a
   v0.5 producer can supply. An implementer cannot know which `require` claims toolchain 0.1
   accepts.
2. **A "correct" card does not type-check.** B14.3's fix writes `|> $.to_spd() orelse ..`;
   `to_spd` can fail (`!NotSPD`), so by s15.3 the mark must be `!>` (`Q25803
   chain_plain_mark_adds_member`), and `$` pipelines are v0.5 while s14 is v0.
3. **Lambdas in v0.** s0.5 allows only a sensor `map` lambda in v0, but the v0 `anytime fn`
   example (s15.6) writes `residual |y| abs(..)`.
4. **Worked examples break the unit rule.** s34.5 writes `u: V` and `Pwm<V>`; s7.1 says a bare
   unit head is `R20102 kind_ambiguous_type`. s14.1/B14.3 write `spd<N>` and `chol<N>` without
   the element type their own definitions require.
5. **Simulator backends.** s36.8 lists `host`, `verilator` and `renode` as v0 backends; lithos
   1.4 ships only `host` in toolchain 0.1 and `renode` in 0.2.

Undefined:
6. **No controller output path.** s34.5 states its own controller "does not build as written":
   no conversion from a controller voltage to a PWM duty is spelled. The headline control use
   case has no complete v0 program outside the BLDC example's helper functions, whose bodies live
   in a conformance fixture, not the spec (G.1).
7. **No unit-carrying matrix or vector literal** is shown anywhere (see guesses in section 2), so
   the Hart-units feature cannot be written for a const gain without guessing.
8. **No single grammar.** Productions are scattered across about 23 files (~54 `:=` lines); the
   full keyword list lives in the lithos tree (`keywords.md`). `world`, `bind` and `step` open
   `{` blocks but are not in s2.0 rule 1's keyword list.
9. **Matrix performance**: no numeric target (s14.4). `PidCfg`/`PidState` fields are defined in
   lithos 4.12, not here.

Hard to use:
10. **Ceremony.** The smallest task program needs `use`, `policy`, an 8-key `runtime`, unused
    pins, reset cause, a run line with budget and a supervision root (G.0c). Section 1's monitor
    is about 80 lines of declarations before logic.
11. **Vocabulary size.** 18 reserved words but about 280 position-dependent clause words, 140+
    std names and 36 operator tokens (s2.4), including six division operators.
12. **Diagnostic surface.** Hundreds of `Q`/`R`/`T` codes; many rules are stated only inside long
    single paragraphs (s0.5, s20.0, s31.2.13) that mix rule, rationale and worked numbers.
13. **Timing is never proved in 0.1.** Every budget is declared and measured; the RTA "proof"
    rests on those declared numbers plus transcribed profile costs (s0.1, s31.2.25-26).
