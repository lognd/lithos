# Using cup

Status: current

`cup` is the checker of cuprite, the board language of lithos. This page says what the `cup`
built from this tree does today. Build it first ([Building lithos](build.md)). The language
itself is specified in the [cuprite specification](spec/cuprite/README.md), which describes
much more than is built.

`cup check` is the first step of every example: it writes the board's netlist, and `qz` reads
that netlist for the pins and peripherals of the firmware ([Using qz](using_qz.md)).
For example: `cd examples/blinky`, then `../../target/debug/cup check` (after `cargo build -p cup`;
the binary is under `$CARGO_TARGET_DIR/debug` if you set that variable, `.exe` on Windows). It
should end `check: 0 error, 0 report; exit 0`.

Terms (netlist, facet, ERC, carry, workspace) are defined under 'Words used here' in
[Using qz](using_qz.md#words-used-here). A `.lart` file is a typed file one tool writes for
another to read; `cup` writes the netlist as one.

## Verbs and flags

```text
cup check [<board>] [--workspace <dir>] [--deny-unchecked]
```

| Part | Meaning |
|---|---|
| `check` | the only verb built: reads the boards of the workspace, forms each netlist and writes it |
| `<board>` | check only the board of that name: the name after `board` in the `.cup` file (`sensor_board`), not the `sensor_board@b` printed in the output, where `@b` is the revision; with none, every board of every member is checked |
| `--workspace <dir>` | the workspace to read, instead of the one around the current directory; written twice, the last value is used and nothing is said; the value is the next word (`--workspace ws`, not `--workspace=ws`), and the `=` form or a missing value is `M00104 argument_unresolved` |
| `--deny-unchecked` | refuse any board with an item reported unchecked (below); given once |

The workspace is the nearest directory, from the current one upwards, whose `lithos.toml` has a
`[workspace]` table. Run from anywhere else (the repository root, a directory with no
`lithos.toml`) or with a `--workspace` that is not one, `cup` and `qz` print `M00125
manifest_incomplete: missing [workspace]` and exit 1: `cd` into the example, or pass
`--workspace <dir>`; the directory is where the upward search for the `lithos.toml` starts, and
`--workspace` takes the next word even if it starts with `--`, so `cup check --workspace --deny-unchecked`
reads `--deny-unchecked` as the directory and does not set the flag. In your own project, add a `[workspace]` table with `members = [...]` to its `lithos.toml`. A board is a `.cup` file under a member directory; `derived/` and
directories whose name starts with `.` are not read.

Any other verb, and no verb at all, is refused as `M00104 argument_unresolved`, exit 1. `cup export` is the one
verb that is named and not built: it prints ``cup: not built: the verb `export` `` followed by `  = note: a limit of this toolchain build; the workspace may be valid as written` on stderr, and exits 3.
The line `check: 0 error, 0 report; exit 3` that follows the `not built` message reads like
success: exit 3 is not success.

There is no `--help`, `--version` or `--format`; an unknown flag, `--deny-unchecked` written
twice or a second board name is `M00104 argument_unresolved`.

## What a run prints

For each board, in this order (`not checked`, `unchecked claims` and the notes go to stderr; the
arrow line and the last line go to stdout, so a terminal may interleave them differently):

The transcript below is shortened: a real `not checked` line lists every name, and the counts
are those of this board and of an earlier build (the erc count falls as electrical rules gain
code, so your build prints the current number).

```text
cuprite:sensor_board@b: not checked: assumed, carry, correlated, erc:E10, erc:E11, ..
cuprite:sensor_board@b: unchecked claims: 7 require rows, 23 other rows, and N erc rows; none of them changes the exit code
cuprite:sensor_board@b -> .lithos/run/board/cuprite/sensor_board@b.board_netlist.lart
check: 0 error, 0 report; exit 0
```

- `not checked:` names the rules this build did not run on that board: the `erc:E<n>` rows
  that have no running code yet (the list shrinks as rules land, so the number you see depends
  on the build), and the rows the board itself uses that cup reads and does not evaluate
  (`require`, `carry`, `mech`, `testpoint` and others). The list differs per board. A name on
  it is never a pass.
- A name written `erc:E<n> unproved` means the rule ran and could not prove the board, for a
  fact it needs and the board or a part facet does not state. A second line,
  `<board>: unproved: erc:E<n>: <reason>`, names the fact. It counts as unchecked, never as a
  pass, and `--deny-unchecked` refuses it.
- `<board>: checked: no subject: erc:E<n>, ..` lists rules that ran and found nothing in the
  board to judge (for example no I2C bus for an I2C rule). It is a statement about the board,
  not a pass of the rule on a part. It is printed only when the whole netlist was read; on an
  incomplete one the row stays on `not checked`.
  The `unproved` and `checked: no subject` lines are printed only when they apply; the
  example above shows neither.
- `unchecked claims:` counts the `require` rows, the other listed rows and the `erc` rows (the
  unproved ones included). It does not change the exit code.
- `<board> -> <path>` is the netlist just written under `.lithos/run/`; the run cache is not
  committed.
- `check: <n> error, 0 report; exit <c>` ends every run.

Seeing `not checked` lines is normal on a clean run: it lists what was not evaluated and is never a failure.

A board can also print these on stderr:

- `<board>: note: driver_contention: net spi1_miso: output of a.sdo, b.sdo not read`. A net with
  more than one output pin on it is listed and not judged: cup does not decide whether the
  drivers are ever active together. Whether such a net is safe is not checked.
- `<board>: layout not compared: ..` or `layout lists: ..` and `layout compared with <file>; not
  compared: ..`, when the board names a `.kicad_pcb` file: the part of the layout that was read,
  and what was not compared.
- `note: the committed <path> is what a build reads, not the file just published`, when a
  committed copy of the netlist exists under `derived/`.

What cup does check today is the structure of the board: a name that does not resolve, a pin
used as a peripheral signal that is not an alternate function of that pin (`C52201 af_illegal`),
an unconnected pin (`C50101 unconnected_pin`) and the other refusals of the [code
registry](spec/CODES.md). A refusal prints the diagnostic (code, slug, message, place) on stdout
and exit 1.

Some names on the `not checked` line, one clause each. `carry` is a typed, hashed `.lart` file that moves a fact from the tool that writes it to the one
that reads it (the board's netlist is one: a `carry board_netlist: ..` row of the board); cup keeps the
export of the board and does not read it back. `driver_contention` is the note above. `pull_path`,
`pull_rise_time`, `pull_sink_limit` and `pull_supply_budget` are the pull-up rules of an
open-drain bus (path, rise time, sink current, supply budget); a name is listed when a fact
the rule needs is not written. `parasitic` (a declared bus capacitance), `correlated` (parts
that share a reel or tempco), `leak_allowed` (the leakage a back-powered rail may take) and
`assumed` (a counted waiver) are rows the board writes and cup reads without evaluating. `erc`
is the electrical rule check, numbered `E<n>`. The definitions are in the [cuprite board
model](spec/cuprite/7_3_board_model.md) and the [obligations](spec/cuprite/7_5_erc_obligations.md).

## --deny-unchecked

Without the flag the lists above never change the exit code. With it (decision
[N14-L502](spec/DECISIONS.md#n14-l502)), every board that reports an unchecked item is refused
as `M00129 unchecked_denied`, exit 1, naming the board and each item, `erc:E<n> unproved`
included. While any `erc` row has no running code it is among the items, so on this build
`cup check --deny-unchecked` refuses every board and writes nothing. It is for a future build in which the list can be empty;
do not put it in a script yet.

## A refused run leaves no netlist

Before it reads the boards, `cup check` removes the netlists an earlier run wrote for the
selected boards. A refused run (or a run with `--deny-unchecked`) therefore leaves none, and
`qz` then stops with `R26003 subject_unresolved` until `cup check` succeeds again.

## Exit status

Exit 3 is not success: a run that prints `check: 0 error, 0 report; exit 3` has refused nothing
and built nothing it was asked for (a `not built` form or verb).

| Status | Meaning |
|---|---|
| 0 | the board or boards were read and the netlist written |
| 1 | an error in the board or the command line (including `M00129` and an unknown board name) |
| 2 | an environment problem: a file could not be read or written; repair and rerun |
| 3 | something this toolchain has not built (a form of the board, or `cup export`), or a toolchain defect |

Statuses 4 and 5 of the [exit classes](spec/lithos/10_tools/10_1_lithos_cli.md) are not returned by
`cup` today.

## Where this is tested

`crates/cuprite/cup/tests/cli.rs` runs `cup` on throwaway workspaces: the verbs and flags, the exit
classes, `--deny-unchecked`, a refused run leaving no netlist, and `--workspace` taking the next word.
The conformance cases with programs are `conformance/cuprite/C50101_unconnected_pin`,
`conformance/cuprite/C52201_af_illegal` and `conformance/lithos/M00104_argument_unresolved`. The cases
for `M00125 manifest_incomplete`, `M00129 unchecked_denied` and `M00113 toolchain_mismatch` are stubs:
the code is reserved and no refuse or accept program exists yet.

## What is not checked yet

- Most electrical rules have no code yet (the `erc:E<n>` rows on the `not checked` line), and a
  rule that runs can leave a board `unproved`; a board that passes `cup check` is a board
  whose structure was read, not a board that is safe to build.
- The part facets in the examples are fixtures with illustrative values, not vendor data.
- There is no export (`cup export` is refused), part pick or manufacturing output.
- The layout comparison covers only what its `not compared` list does not name.
