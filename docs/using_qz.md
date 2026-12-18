# Using qz

Status: current

`qz` is the compiler of quartzite, the firmware language of lithos. This page says what the
`qz` built from this tree does today. Build it first ([Building lithos](build.md)). The language
itself is specified in the [quartzite specification](spec/quartzite/README.md), which describes
much more than is built.

## Verbs and flags

| Command | What it does |
|---|---|
| `qz check` | reads and checks the program, runs every refusal a build makes and lists them all; writes no file |
| `qz build` | checks, then writes the ELF image and two companion files |
| `qz test` | checks the names of the test files and judges each `test` item; executes none yet (below) |
| `qz --version` | prints the version |

| Flag | Meaning |
|---|---|
| `--workspace <dir>` | the workspace to read, instead of the one around the current directory |
| `--format text` or `--format json` | how diagnostics are printed; `text` is the default |
| `--deny-unchecked` | on `check` and `build`: refuse any item the run reports unchecked (below) |

Write a flag's value as the next argument: `--format json`, not `--format=json`. There is no
`--help`. The other verbs and flags of the specification (`flash`, `--release` and the rest) are
refused by name. `qz test` reads the test items and executes none yet: it first checks the names the test files use
(the same check as `qz check`, which refuses an unknown task, parameter, board net, world or `expect`
name with `R20201 name_unresolved` or `Q18212 expect_not_probe`), refuses a `skip` without `assumed(..)`
as `T10101 skip_unwaived`, then prints `tests: executed N (passed P, failed F), waived W, refused R,
not executed X` and one line per test it did not execute, naming the file, the test and the reason.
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

`cup check` (built with `cargo build -p cup`) writes the board's netlist under `.lithos/run/`,
which `qz` reads. `qz build` writes these files under `derived/quartzite/blinky/`:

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

A second kind of message begins with `qz: not built:`. It means that the program uses something
this toolchain does not implement yet. The program may be valid.

## Exit status

| Status | Meaning |
|---|---|
| 0 | no error |
| 1 | an error in the program or the command line |
| 3 | something this toolchain has not built, or a toolchain defect |
| 5 | a release was asked for and refused |

## What is not checked yet

- The board gets no electrical rule check: `cup check` forms the netlist only, and `qz` reads
  the netlist of its last run, so run it again after editing the board.
- The build's own list of checks not run names the rest.
- A program that writes `require`, `progress` or `variant` claims gets one stderr line from `qz check` and
  `qz build`, `unchecked claims: <r> require, <p> progress, <v> variant claims are read, not proved; ..`.
  It counts the claims, the names they observe and the evidence names, and lists each observed name that
  is neither declared by the program nor a name of the board. Those names are listed, not refused: the
  names a claim observes are the pins of a `Plant@1` carry, which this toolchain does not read (spec
  quartzite 35, decision N14-Q285). The exit code is the one without the line.
- `--deny-unchecked` (decision N14-L502) turns those reports into a refusal. It is opt-in, given once
  in any position (`qz build --deny-unchecked`, `qz --deny-unchecked check`; twice is `M00104
  argument_unresolved`), and without it nothing changes. With it, `qz check` refuses a program whose
  `unchecked claims` line exists, and `qz build` also refuses any check of the `not a release input`
  list: `M00129 unchecked_denied`, exit 1, naming the program and each item. A refused build writes
  nothing and removes the image an earlier build published. No build of this toolchain has an empty
  `not a release input` list, so `qz build --deny-unchecked` always refuses; `qz check
  --deny-unchecked` passes a program that writes no claim. This is not `--release`, which is refused
  by `M00113`.

## The subset that builds

The toolchain builds what the example needs and a little around it: tasks that take an `Output`,
`bool` state, periodic `run` lines with a written budget, a runtime block, one supervision root.
It has no profile, so the `#![profile(..)]` line that opens the programs of
[First programs](spec/quartzite/00_front/01_first_programs.md) is refused.

Peripheral takes that lower, each from the part facet and the clock rows, and what each refuses by name:

- `board.usart<n>.take(..)` reads `baud:`, `frame:` (`.8n1`, `.8e2`, `.7o1`; 7 to 9 data bits, parity `n`, `e` or `o`, 1 or 2 stop bits, and a word of at most 9 bits counting the parity bit, so `.9e1` is refused), `tx_queue:` and the pins; a baud over the 2% error limit is `Q06101 clock_baud_unreachable`.
- `board.i2c<n>.take(speed: ..)` selects a row of the part's `timingr` table by kernel clock and speed (N14-L493). Without `speed:` it is `Q07207 decision_i2c_speed_missing`; a pair with no row, or a board with no `i2c_bus` rise and fall for the bus, is `Q07009 hardware_absent`; a board edge time above the row's or the mode limit is `Q03517 elec_bus_rise_time`. The board states `i2c_bus: { i2c1: { fall: 80ns, rise: 250ns } }` (keys in sorted order). No solver derives a word; the chip rows in the fixtures are not verified against RM0440.
- `board.spi<n>.take()` with no argument enables the clock and writes nothing else (`spi <name>: clock gate only`). `board.spi<n>.take(sck: .., max: ..)` also starts the master (`start_spi`) and writes the baud divider (`spi_cfg`): the least divider of the block's `divide` list whose clock is at or below `sck:` (rounded up, never faster than asked; N14-L494). `sck:` above `max:` (the part's limit) is `Q03512 elec_spi_clock_above_max`, checked first; no `sck:` is `Q07208 decision_spi_sck_missing`; no `max:`, or no divider reaching `sck:`, is `Q07009 hardware_absent` (the take never clamps to the slowest). The build report gives requested, achieved and the reconfigure cost. Any other argument is refused naming it; the chip rows in the fixtures are not verified against RM0440.
- `board.tim<n>.take(..)` as a PWM take; what it does not build is refused by name as `qz: not built:`, for example PWM on the reset clock, `.idle_levels`, `dead_time:` without `out_n:`, a pair across two bridges and channels of two timers.
- A peripheral the part facet has no row for is `Q07009 hardware_absent`.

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

A plain `const` of an integer or `fixed<iN, f>` type with no unit, or of type `bool`, is an operand
of a write and of a comparison, arithmetic or `and` expression in a task body, read as
its exact value; a `const` with a unit is not a scalar operand and is refused by name.

A `shared T` parameter `n` is written with `n.write(e);` and read with `let v = n.read();`, in a lock or out of it:
each is one access, and a read followed by a write of a value computed from it, with another task writing the
object, is `Q34134 shared_rmw_split` unless both sit in one `lock n { .. }`. `n.read();` as a statement and
`n.read(..)` with an argument are refused by name.
