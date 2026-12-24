# lithos

lithos is a family of type-checked languages for engineering hardware: firmware, FPGA logic,
circuit boards, mechanics and fluids. The aim is that a design mistake is reported by a
compiler, with a file and a line, before it reaches a bench.

| language | tool | for |
|---|---|---|
| quartzite | `qz` | firmware (built today, a subset) |
| cuprite | `cup` | circuit boards: parts, nets, rails (netlist only today) |
| galena | `gln` | FPGA logic (specified, not built) |
| hematite, fluorite | `hem`, `flu` | mechanics; fluids and thermal (specified, not built) |

The shared kernel is regolith; `lithos` is the umbrella command (a stub today).

It is in early development, with no release. Today one path works end to end: `cup` forms a
board's netlist, and `qz`, the compiler of the firmware language quartzite, checks the example
program and builds it into an ARM ELF image. Nothing it builds is verified for timing, stack or
electrical rules, and the image is not for a device that matters.

Terms: a netlist is the board's parts and connections as `cup` writes them; an ELF image is the
firmware file `qz build` writes. More in the [glossary](docs/spec/GLOSSARY.md) and in "Words
used here" in [Using qz](docs/using_qz.md).

## Why a type-checked hardware language

In firmware written in C, a bare `500` may mean milliseconds, ticks or hertz, a pin is a number,
and forgetting to supervise a task is silent. In quartzite a number carries its unit, the pins
and peripherals of the program come from the board's netlist, and the policy a program states is
enforced (for the rules this build implements; the rest are listed as not checked).

This is the heart of [the example program](examples/blinky/blinky/blinky.qz), which blinks an
LED on a board described by a netlist (lines 1, 20, 21 and 23 of `blinky.qz`; the runtime block
and the policy line are left out):

```text
use cuprite:sensor_board@b.board_netlist as board;
// ..
task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }
run blink(board.led)                              every 500ms budget 20us;

supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf blink; }
```

Reading it: `use ..` imports the board's netlist (`@b` is the board revision); `Output` is a pin
the board declares as an output; `run .. every 500ms budget 20us` runs the task each 500 ms with
a 20 us execution budget; `supervise` ties the task to the watchdog (`leaf blink`): `every 250ms` is
the watchdog kick period and `startup 1.5s` is the time the watchdog allows from reset to the first
kick (quartzite 21.4).

Drop the unit, so that the line reads `every 500 budget 20us`, and `qz check` stops there:

```text
R25201 dimensionless_literal: `500` has no unit where `a duration` is expected. Write the unit after the number, for example `500ms`.
  --> blinky/blinky.qz:21:57
```

Delete the `supervise` line, so that nothing restarts the chip if `blink` hangs, and it reports
`Q37202 decision_watchdog_missing` and says which line to write.

## Quickstart

You need git, [rustup](https://rustup.rs) (the pinned Rust version is installed for you) and a C
linker for the host, to build lithos itself (the firmware it builds needs none).

```sh
git clone https://github.com/lognd/lithos
cd lithos
cargo build -p cup -p qz
cd examples/blinky
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

Run these from `examples/blinky` (from the repository root they stop with `M00125
manifest_incomplete`). If you set `CARGO_TARGET_DIR`, use that directory instead of `target`.
Run `cup check` first. `cup check` prints the path of the netlist it wrote and the rows it did
not check: a screenful of names (`not checked: assumed, carry, erc:E10 ..`) and an `unchecked
claims` line. Both are expected: they list what was read and not evaluated (see "What is not
checked yet" in [Using qz](docs/using_qz.md)); none is an error. `erc:E<n>` are electrical rules not
run yet. `qz check` prints:

```text
check: 0 error, 0 report; exit 0
```

Check the exit code (`echo $?` in Git Bash, `$LASTEXITCODE` in PowerShell): 0 is success, and 3
means the tool refused something it has not built, even when the summary line says `0 error`.
If `qz` says `R26003 subject_unresolved` and its `= fix:` line suggests `git checkout`, ignore
that line and run `cup check` (the wording of that fix is a known defect).

`qz` reads the netlist that `cup check` wrote, so the order matters. A `cup check` that is
refused, for example by `--deny-unchecked`, removes that netlist; `qz` then stops with
`R26003 subject_unresolved` until `cup check` succeeds again. A `not built` message is followed
by a summary line that still says `0 error`: the exit code (3) is what tells you the run did not
succeed.

There is no `--help`. `qz` has the verbs `check`, `build` and `test`; `cup` has `check`. See
[Using qz](docs/using_qz.md) for the flags.

The commands write `.lithos/` and `derived/` inside the example (`derived/quartzite/` and `.lithos/` are ignored by git). Copy the example
first if you want a clean tree (see "Write your own" for running from a copy).

`build` writes `@default.elf`, a low-level listing and an annotation file under
`derived/quartzite/blinky/`. It first lists the checks that are specified and not run yet, so
the image is not a release input.

There is also a `lithos` binary; it is a stub that prints nothing and exits 3
([Using lithos](docs/using_lithos.md)).

On Windows, clone with `git clone -c core.longpaths=true` (some paths are long); the binary is
`qz.exe`. Run the commands above in PowerShell or Git Bash (cmd.exe needs backslashes in
`..\..\target\debug\cup`). See [Building lithos](docs/build.md),
[Using cup](docs/using_cup.md) and [Using qz](docs/using_qz.md) for more.

## Write your own

There is no `qz new` and no minimal workspace. Copy `examples/blinky` to a new directory outside
the repository, edit `blinky/blinky.qz`, and run `cup check` then `qz check`. The copy has no
`../../target/debug/`: call the binaries by absolute path (for example
`/path/to/lithos/target/debug/cup check`) or put that directory on `PATH`. Programs from the
specification's [First programs](docs/spec/quartzite/00_front/01_first_programs.md) page are
refused as `not built` (`#![profile]` is not built): delete the `#![profile]` line and write each
decision the profile would default (the policy line, `let cause`, a `runtime` block, a
`supervise` line), as `blinky.qz` does. The smallest edit that works: change `every 500ms` to
`every 200ms` and rerun. A new board needs its own `.cup` (about 125 lines for blinky's); copy
`board/sensor_board.cup` the same way. The workspaces under [examples/](examples) are the
templates for what builds today; `examples/hello` builds but prints nothing, and keeps the program
that does not build yet as a `.gap` record (its README lists what is not built).

Mistakes and what they report: `every 500` is `R25201 dimensionless_literal`; deleting the
`supervise` line is `Q37202 decision_watchdog_missing`; `led.set(1)` is `R25301 kind_mismatch`
(the `= note:` line says a number was written where a bool is expected).

## What works today

- `cup check`: compiles a board of the supported subset to its netlist, which `qz` reads. No
  electrical rule check runs yet ([Using cup](docs/using_cup.md)).
- `qz check`: reads the workspace, the program and the board's netlist, and reports errors with a
  code, a message and a position, as text or JSON (`qz --format json check`).
- `qz build`: compiles and links the program with lithos's own backend and linker, with no C
  toolchain for the target.
- A subset of quartzite: what [the example](examples/blinky) uses and a little around it. A
  program outside it is refused as `not built`.

## Planned

None of this is built. It is what the specification describes.

- The rest of quartzite, with `qz test`, `qz flash` and release builds that carry their timing,
  stack and electrical checks.
- The rest of cuprite (`cup`): electrical rule checks, part picks and exports.
- galena (`gln`, FPGA), hematite (`hem`, mechanics) and fluorite (`flu`, fluids and thermal).

Some mistakes you might expect to be caught are not yet: two tasks driving one pin, or a task
that is never run (`cup` lists nets with more than one output as notes and does not judge them).

## Documentation

| Read | For |
|---|---|
| [Building lithos](docs/build.md) | prerequisites, build, tests, contributing |
| [Using cup](docs/using_cup.md) | the board checker: verb, flags, outputs, limits |
| [Using qz](docs/using_qz.md) | commands, flags, outputs, diagnostics, limits |
| [Using lithos](docs/using_lithos.md) | the `lithos` command, a stub today |
| [Specification](docs/spec/README.md) | the languages and the toolchain as designed |
| [Documentation index](docs/README.md) | everything else |

## Repository layout

| Path | Contents |
|---|---|
| `crates/` | the Rust workspace: the shared kernel (`regolith`), the toolchain (`lithos`, with the manifest and package reader `magnetite`), the products (`cuprite`, `quartzite`), the simulator (`lithos-sim`, under `sim`; no verb is built yet) and the producer crates (`feldspar-stats`, under `feldspar`) |
| `docs/` | the specification and guides |
| `examples/` | the example workspaces (one directory each; `ls examples`); every one passes `cup check`, `qz check` and `qz build` (exit 0) and `qz test` ends exit 3 (nothing is executed). Start with `blinky`; `hello`, `bldc_esc`, `apogee_fc`, `quad_fc` and `grow_node` are stress tests whose READMEs list what is not built (`hello` prints nothing on purpose: its README says why) |
| `conformance/` | conformance cases ([about](conformance/README.md)) |
| `design/` | grimble models of the toolchain's design |
| `tools/` | repository scripts and specification gates ([about](tools/README.md)) |
| `changelog.d/` | one changelog fragment per change; a few name `board_study/`, a working directory that is not part of this repository |

## License

- Specification and book text, and the keyword cards: CC BY 4.0 ([LICENSE-DOCS](LICENSE-DOCS)).
- Software, conformance fixtures and tools: MIT ([LICENSE](LICENSE)).
- The `std` packages and first-party code that lands in a user image: MIT-0 (lithos 14.7.1,
  decision N14-L394; the file `LICENSE-MIT-0` is not in the repository yet).
- Generated output carries no license condition.
- The simavr-derived test harness, when added: GPL, a separate artifact, never linked into MIT
  code.
