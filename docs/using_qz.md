# Using qz

Status: current

`qz` is the compiler of quartzite, the firmware language of lithos. This page says what the
`qz` built from this tree does today. Build it first ([Building lithos](build.md)). The language
itself is specified in the [quartzite specification](spec/quartzite/README.md), which describes
much more than is built. The board side is [Using cup](using_cup.md).

## Words used here

Longer definitions are in the [glossary](spec/GLOSSARY.md).

- netlist: the board's parts and connections as `cup check` writes them; `qz` reads it for pins and peripherals.
- facet: a file of facts about one part (pins, limits). The ones in the examples are fixtures with illustrative values.
- fixture: a file written for tests and examples, not taken from a vendor datasheet.
- lowered: turned into code in the image. A line the program states that `qz` keeps and makes no code or check from is carried, not lowered.
- waiver: a written, counted exception to a refusal; `policy { waivers: .. }` sets how many are allowed.
- not a release input: the image was built, but checks the specification requires did not run; do not flash it to anything that matters.
- unchecked: the tool read the item and did not evaluate it. It is never a pass.
- refused by name: the program uses a form this build does not implement, so `qz` prints `qz: not built: ..` and exits 3. It is not a registered code, and the program may be valid.
- ELF: the executable image `qz build` writes; the companion files are its annotation files (the low-level program text and the build report).
- task, `run`, budget: a task is a unit of firmware; a `run` line gives it a period and a written time budget (`run blink(board.led) every 500ms budget 20us;`).
- kernel clock, `timingr`: the clock that feeds a peripheral, and the part's table of i2c timing words, one row per (kernel clock, speed) pair.
- alternate function: the pin setting that connects a pin to a peripheral signal.
- supervision root: the `supervise root: Watchdog(..) every .. startup .. { leaf ..; }` line of `examples/blinky/blinky/blinky.qz`, which names the tasks a watchdog keeps alive.
- carry: a typed file one tool writes and another reads; the board's netlist is a carry, written as a `.lart` file.
- erc: the electrical rule check of cuprite; `E<n>` numbers its rules.
- workspace: the directory tree whose `lithos.toml` has a `[workspace]` table; a member is a directory it lists.
- file extensions: `.qz` firmware, `.cup` board, `.cupp` part facets, `.qzp` register blocks, `.qzf` chip facts.
- `derived/` holds committed outputs of a build; `.lithos/run/` is the run cache (the netlist), not committed.
- `LIR@1`: the format of the low-level program text a build writes.
- `Plant@1`, `unmodelled`, `proved_by`: parts of a claim about the physical world (a plant model, an error band, the unit that discharges a board requirement). They are read and listed, not proved.

## Verbs and flags

```text
qz check | qz build [<variant>] | qz test   [--workspace <dir>] [--format text|json] [--deny-unchecked]
qz --version
```

`<variant>` names a variant a program declares; no example declares one, so write `qz build`.
A second argument, or any argument to `check`, is `M00104 argument_unresolved`.

| Command | What it does |
|---|---|
| `qz check` | reads and checks the program, runs every refusal a build makes and lists them all; writes no file |
| `qz build` | checks, then writes the ELF image and two companion files |
| `qz test` | checks the names the test files use and refuses a bad `skip`; executes no test yet, so every run ends `tests: executed 0 ..` and exit 3 (not a failure of your program; below) |
| `qz --version` | prints the version (`qz 0.1.0 build=none` from a source build; a `build=none` qz cannot do a release build, see `--release` below) |

| Flag | Meaning |
|---|---|
| `--workspace <dir>` | the workspace to read, instead of the one around the current directory |
| `--format text` or `--format json` | how diagnostics are printed; `text` is the default |
| `--deny-unchecked` | on `check` and `build`: refuse any item the run reports unchecked (below) |

With `--format json` a run ends with one summary record, for example
`{"v":1,"summary":true,"verb":"check","selector":null,"counts":{"error":0,"report":0,..},"exit":0}`;
the `exit` field is the exit status.

Write a flag's value as the next argument: `--format json`, not `--format=json`. There is no
`--help`. A verb or flag the specification names and this build has not built (`flash`, `pin`,
`show`, `explain`, `profile`, `accept`, `bind`, `--member`, `--depfile`, `--carries`, `--as-of`,
`--inject-defect`) prints `qz: not built: ..` and exits 3, after a summary line that says
`0 error`: exit 3 is not success. A name it does not know (`diff`, `why`, `--help`) is `M00104`,
exit 1, except after `qz test`: a flag it does not know there is refused as `not built`, exit 3
(this build; it is not `M00104 argument_unresolved`).
`--format records` is also `not built`, exit 3; `--format xml` is `M00104 argument_unresolved`, exit 1,
and `qz --version` takes no verb and no `--deny-unchecked` (`M00104 argument_unresolved`); `--format` and
`--workspace` are accepted beside it and change nothing.
`--release` is `M00113 toolchain_mismatch`, exit 5 (a `build=none` qz equals no `[toolchain]` pin,
so it refuses every release build; [N14-L425](spec/DECISIONS.md#n14-l425)).
`qz test` reads the test items and executes none yet. It does, in order:

1. checks the names the test files use, the same check as `qz check`: an unknown task, parameter,
   board net, world or `expect` name is `R20201 name_unresolved` or `Q18212 expect_not_probe`;
2. refuses a `skip` without `assumed(..)` as `T10101 skip_unwaived`;
3. prints `tests: executed N (passed P, failed F), waived W, refused R, not executed X` and one line
   per test it did not execute, naming the file, the test and the reason.

A test it did not execute is never counted as passed; while any is not executed the exit is 3.

## The example workspace

[examples/blinky](../examples/blinky) is the smallest project that builds.

| Path | Contents |
|---|---|
| `lithos.toml` | the workspace manifest: its members and local packages |
| `blinky/blinky.qz` | the program |
| `board/sensor_board.cup` | the board's source |
| `pkgs/` | the local library packages: chip facts and part facets |

```sh
cd examples/blinky
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

If you set `CARGO_TARGET_DIR`, replace `../../target` with that directory. Show the exit status
with `echo $?` (Git Bash) or `$LASTEXITCODE` (PowerShell). A run from `examples/blinky` ends
`0 error, 0 report; exit 0` for `cup check`, `qz check` and `qz build`; `qz test` is described
below.

`cup check` (built with `cargo build -p cup`) writes the board's netlist under `.lithos/run/`,
which `qz` reads. If you run `qz` before `cup check`, or after a refused or cleaned run, `qz`
refuses with `R26003 subject_unresolved` and a `= fix:` line that tells you to restore a file
from version control. Ignore that line: run `cup check`, then `qz` again. (The wording of that
fix is a known defect of this toolchain.)

`qz build` writes these files under `derived/quartzite/blinky/`:

| File | Contents |
|---|---|
| `@default.elf` | the firmware image |
| `@default.lir` | the low-level program, as `LIR@1` text |
| `@default.annotation.json` | the annotation file |

It then lists the checks that the specification requires and this build does not run, starting
with `not a release input`. Treat the image as unverified: it has not been checked for stack
depth, timing or electrical rules.

## Diagnostics

A diagnostic is a code, a slug, a message and the place in the source:

```text
<code> <slug>: <message>
  --> <file>:<line>:<column>
```

Codes are listed in the [code registry](spec/CODES.md).

The first sentence after the slug is the registry's general description of the code; it can be
broader than your mistake. The line that starts `= note:` is about your line, and a `= fix:` line
says what to write. A reference such as `(21.4)` or `(3. Syntax)` is a section number of the
quartzite specification (`docs/spec/quartzite/`); cuprite numbers are `7.x` and shared ones are
written `lithos N`. Find a section with `grep -rn "^# 21.4" docs/spec` (PowerShell:
`Get-ChildItem -Recurse -File docs/spec | Select-String '^# 21\.4'`).

Example: in `examples/blinky/blinky/blinky.qz`, change line 20 from `led.set(on);` to `led.set(1);` and run
`qz check`:

```text
R25301 kind_mismatch: Same dimension, different kind (..)
  --> blinky/blinky.qz:20:72
  = note: a number `1` where a `bool` is expected
check: 1 error, 0 report; exit 1
```

The registry paragraph (shortened here) talks about torque and energy; the `= note:` line is the
cause. The case `conformance/lithos/R25301_kind_mismatch__and_number_operand` is the same code in
a smaller program (see Where this is tested).

A second kind of message begins with `qz: not built:`. It means that the program uses something
this toolchain does not implement yet. The program may be valid.

## Exit status

| Status | Meaning |
|---|---|
| 0 | no error |
| 1 | an error in the program or the command line |
| 2 | an environment problem (a file could not be read or written); repair and rerun |
| 3 | something this toolchain has not built, or a toolchain defect |
| 4 | a read-only run would have written a file; reserved, `qz` does not return it today |
| 5 | a release was asked for and refused |

`qz test` exits 3 while any test is not executed, which is every test today. `cup` has its own
exit table ([Using cup](using_cup.md#exit-status)).

## What is not checked yet

- The board gets no electrical rule check: `cup check` forms the netlist only, and `qz` reads
  the netlist of its last run, so run `cup check` again after editing the board.
- The build's own list of checks not run names the rest.
- A program that writes `require`, `progress` or `variant` claims gets one stderr line from `qz check` and
  `qz build`, `unchecked claims: <r> require, <p> progress, <v> variant claims are read, not proved; ..` (shortened here; the real line goes on to the counts and names).
  It counts the claims, the names they observe and the evidence names, and lists each observed name that
  is neither declared by the program nor a name of the board. Those names are listed, not refused: the
  names a claim observes are the pins of a `Plant@1` carry, which this toolchain does not read (spec
  quartzite 35, decision [N14-Q285](spec/DECISIONS.md#n14-q285)). The exit code is the one without the line.
- `--deny-unchecked` (decision [N14-L502](spec/DECISIONS.md#n14-l502)) turns those reports into a refusal. It is opt-in, given once
  in any position (`qz build --deny-unchecked`, `qz --deny-unchecked check`; twice is `M00104
  argument_unresolved`), and without it nothing changes. With it, `qz check` refuses a program whose
  `unchecked claims` line exists, and `qz build` also refuses any check of the `not a release input`
  list: `M00129 unchecked_denied`, exit 1, naming the program and each item. A refused build writes
  nothing and removes the image an earlier build published. No build of this toolchain has an empty
  `not a release input` list, so `qz build --deny-unchecked` always refuses; `qz check
  --deny-unchecked` passes a program that writes no claim. This is not `--release`, which is refused
  by `M00113 toolchain_mismatch`.

## Where this is tested

Each case is a directory under `conformance/` holding a program that is refused (`refuse/`), one
that is accepted (`accept/`) and an `expect.toml`. Some cases are stubs: the code and slug are
reserved and there is no program yet, so not every code named on this page has a pair.

| Behaviour | Case or test |
|---|---|
| a number where a `bool` is wanted, in `and`, `or` and a const operand | `conformance/lithos/R25301_kind_mismatch__and_number_operand`, `__or_number_operand`, `__const_operand_kind` |
| narrowing a `u32` or an `int<a..=b>` without a mode | `conformance/lithos/R25001_narrowing_without_mode__u32_into_u16`, `__u32_to_i32`, `__int_range_state`, `__sat_add_keeps_left_type` |
| `a and b or c` | `conformance/lithos/R10205_precedence_undefined_between_groups` |
| a read then a write of a shared object | `conformance/quartzite/Q34134_shared_rmw_split` |
| baud, spi clock, bus rise time, pct scales | `conformance/quartzite/Q06101_clock_baud_unreachable`, `Q03512_elec_spi_clock_above_max__spi_take`, `Q03517_elec_bus_rise_time`, `Q25505_fixed_scales_mixed` |
| an unknown or repeated argument | `conformance/lithos/M00104_argument_unresolved` |

`crates/quartzite/qz/tests/pwm_cases.rs` runs the R25301, R25001, Q34134, Q06101, Q03512, Q03517 and Q25505 cases above and checks that this page
names what is built; `examples.rs` has an `R10205` test of `a and b or c`. The command line, exit classes, `qz test`, `--deny-unchecked` and the examples are
covered by the other files in `crates/quartzite/qz/tests/` (`cli.rs`, `cli_args.rs`, `exit_classes.rs`,
`test_runner.rs`, `deny_unchecked.rs`, `examples.rs`). A constant with a unit used as an operand is refused
by `examples.rs::an_apogee_fc_variant_with_a_unit_const_operand_is_refused`; that test checks the refusal, not its code.

## The subset that builds

The toolchain builds what the example needs and a little around it: tasks that take an `Output`,
`bool` state, periodic `run` lines with a written budget, a runtime block, one supervision root.
It has no profile, so the `#![profile(..)]` line that opens the programs of
[First programs](spec/quartzite/00_front/01_first_programs.md) is refused.

Peripheral takes that lower, each from the part facet and the clock rows, and what each refuses
by name. The decision column is where the rule is recorded.

| Take | What it reads and writes | Refused as | Decision |
|---|---|---|---|
| `board.usart<n>.take(..)` | `baud:`, `frame:`, `tx_queue:` and the pins. `frame:` is `.8n1`, `.8e2`, `.7o1` and alike: 7 to 9 data bits, parity `n`, `e` or `o`, 1 or 2 stop bits, a word of at most 9 bits counting the parity bit | a baud whose error exceeds 2% (this build has no profile to change the limit): `Q06101 clock_baud_unreachable`; `.9e1` is refused as `qz: not built:` (exit 3): too wide | |
| `board.i2c<n>.take(speed: ..)` | selects a row of the part's `timingr` table by kernel clock and speed. The board states `i2c_bus: { i2c1: { fall: 80ns, rise: 250ns } }` (keys in sorted order). No solver derives a word | no `speed:`: `Q07207 decision_i2c_speed_missing`; a pair with no row, or no `i2c_bus` rise and fall for the bus: `Q07009 hardware_absent`; a board edge time above the row's or the mode limit: `Q03517 elec_bus_rise_time` | [N14-L493](spec/DECISIONS.md#n14-l493) |
| `board.spi<n>.take()` | no argument: enables the clock and writes nothing else (`spi <name>: clock gate only`) | any other argument is refused naming it | [N14-L494](spec/DECISIONS.md#n14-l494) |
| `board.spi<n>.take(sck: .., max: ..)` | also starts the master (`start_spi`) and writes the baud divider (`spi_cfg`): the least divider of the block's `divide` list whose clock is at or below `sck:` (rounded up, never faster than asked). The build report gives requested, achieved and the reconfigure cost | `sck:` above `max:` (the part's limit), checked first: `Q03512 elec_spi_clock_above_max`; no `sck:`: `Q07208 decision_spi_sck_missing`; no `max:`, or no divider reaching `sck:`: `Q07009 hardware_absent` (the take never clamps to the slowest) | [N14-L494](spec/DECISIONS.md#n14-l494) |
| `board.tim<n>.take(..)` | a PWM take | what it does not build, by name as `qz: not built:`: PWM on the reset clock, `.idle_levels`, `dead_time:` without `out_n:`, a pair across two bridges, channels of two timers | |
| any peripheral | | a peripheral the part facet has no row for: `Q07009 hardware_absent` | |

`board.tim<n>.take(at: <rate> +/- <tolerance>, count: .edge | .center, ..)` and `board.adc<n>.take(
trigger: <timer>.update, offset: .., sample_time: ..)` (or `continuous, sample_time: ..`) are
built too; see `examples/bldc_esc/firmware/esc.qz` and `examples/apogee_fc/firmware/apogee.qz`
for working lines. No example uses an i2c or spi take; the cases under
`conformance/quartzite/Q03512_elec_spi_clock_above_max__spi_take/` and `Q03517_elec_bus_rise_time/`
(`accept/src/main.qz`) are the smallest working ones.

The chip rows in the fixtures are not verified against RM0440, the STM32G4 reference manual.

A task body may end a release with `return;` (no value). A branch compares a held reference's
field, or a sense face (`.hi`, `.lo`), with a literal or a named `const` quantity, and a plain
integer field with an integer literal, a `const` integer, a quantity of the same unit and scale,
or another field, in 32 signed bits. A face against a field read at run time, a 32-bit unsigned
field, a comparison of two constants and operands of mixed unit or scale are refused by name.

Two `bool` operands join with `and` or with `or`, both pure and both lowered as one bit operation;
a number operand is `R25301 kind_mismatch`, and `a and b or c` is `R10205 precedence_undefined_between_groups`.

A task `state` or `let` may have type `u32`; it is copied (`seen = big;`, `let m: u32 = big;`) and compared
(`<`, `<=`, `>`, `>=`, `==`, `!=` are unsigned when an operand may exceed `i32::MAX`; the other side must
lie in `0..=4294967295`, so `big > -1` and `big > n` for an `i32` `n` are refused). `+ - *` are exact and built where the result interval lies inside `i32` or inside `u32` (`ticks * ticks` of two
`u16` is `0..=4294836225`); a result in neither, unary `-`, division and a kernel on a `u32` are refused as
`qz: not built:`, because the body has no 64-bit intermediate. `.to(u32, .sat)`, `.to(u32, .wrap)`, `.to(i32, .sat)` and `.to(i32, .wrap)`
convert between the two 32-bit words (`.sat` clamps, `.wrap` copies the bits); any other `.to(..)` of a `u32`, and `.check` or `.trap`, stay refused by name. `a +| b`, `a -| b`, `a *| b` (saturating) and `a +% b`, `a -% b` (wrapping) yield the type of `a`, and a `state` takes `x +|= e;`, `x -|= e;`, `x *|= e;`, `x +%= e;`, `x -%= e;`; `a` must be a typed number, a wrap needs `i8 i16 i32 u8 u16 u32`, and the exact result must still fit 32 bits (`*%` is not in the grammar; a product past 63 bits is refused). A `state` or `let` may also be `int<a..=b>` (two whole literals, `a <= b`, inside `i32` or `0..=4294967295`); it holds exactly that
interval, so a wider store is `R25001 narrowing_without_mode` and `.to(int<a..=b>, .sat)` stores it clamped (`.wrap` only into a machine width). A `u32`
stored into a narrower state without a mode is `R25001 narrowing_without_mode`. `u32` is not read as a `shared`,
`fixed` or unit type.

A plain `const` of an integer or `sq<m, n>` type (the former `fixed<iN, f>`, with `m = N - f`) with no unit, or of type `bool`, is an operand
of a write and of a comparison, arithmetic or `and` expression in a task body, read as
its exact value; a `const` with a unit is not a scalar operand and is refused by name.

A `shared T` parameter `n` is written with `n.write(e);` and read with `let v = n.read();`, in a lock or out of it:
each is one access, and a read followed by a write of a value computed from it, with another task writing the
object, is `Q34134 shared_rmw_split` unless both sit in one `lock n { .. }`. `n.read();` as a statement and
`n.read(..)` with an argument are refused by name.

### Numeric types this qz builds

The `pct` rows follow [section 8.1 of the scaled numbers](spec/quartzite/02_numerics_and_measurement/s08_scaled_numbers.md) (tables 2.1 and 2.4). A width or form that is not built is refused by code, never silently.

| type or form | built | refusal when not |
|---|---|---|
| `pct<u8>` (scale 10^-2, `100% = 100`) | built | |
| `pct<u16>` (scale 10^-4, `100% = 10000`) | built | |
| `Duty` (a `pct<u16>` family type, scale 10^-4) | built | |
| ranged `pct<u8, lo%..=hi%>`, `pct<u16, lo%..=hi%>` | built | |
| `pct<u32>`, `pct<u64>`, signed `pct<i8>` .. `pct<i64>` | not built | `Q25517 pct_form_not_built` |
| any other width (`u7`, `u9`, `u24`, `i24`, bare `pct`, `pct<>`) | not built | `Q25511 pct_width_invalid` |
| a `%` literal with 5 or more decimals; `/`, unary `-`, `abs`, wrap or saturating operators on a pct | not built | `Q25517 pct_form_not_built` |
| `pct` beside a binary or decimal `fixed`, `sq` or `uq` | refused | `Q25516 pct_beside_fixed` |
| `pct` beside a `Band`, a quantity or a dimensionless value outside a ratio position | refused | `Q25520 pct_beside_quantity` |
| `pct<u8>` with `pct<u16>` in `+ - compare min max`, or in a store without `.to` | refused | `Q25505 fixed_scales_mixed` |
| `sq` and `uq` mixed pairings | not decided yet | none yet |
