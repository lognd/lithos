# Using cup

Status: current

`cup` is the checker of cuprite, the board language of lithos. This page says what the `cup`
built from this tree does today. Build it first ([Building lithos](build.md)). The language
itself is specified in the [cuprite specification](spec/cuprite/README.md), which describes
much more than is built.

`cup check` is the first step of every example: it writes the board's netlist, and `qz` reads
that netlist for the pins and peripherals of the firmware ([Using qz](using_qz.md)).

## Verbs and flags

```text
cup check [<board>] [--workspace <dir>] [--deny-unchecked]
```

| Part | Meaning |
|---|---|
| `check` | the only verb built: reads the boards of the workspace, forms each netlist and writes it |
| `<board>` | check only the board of that name; with none, every board of every member is checked |
| `--workspace <dir>` | the workspace to read, instead of the one around the current directory |
| `--deny-unchecked` | refuse any board with an item reported unchecked (below); given once |

The workspace is the nearest directory, from the current one upwards, whose `lithos.toml` has a
`[workspace]` table. A board is a `.cup` file under a member directory; `derived/` and
directories whose name starts with `.` are not read.

Any other verb is refused as `M00104 argument_unresolved`, exit 1. `cup export` is the one
verb that is named and not built: it prints `cup: not built: the verb export` and exits 3.
There is no `--help`, `--version` or `--format`; an unknown flag, a flag written twice or a
second board name is `M00104`.

## What a run prints

For each board, in this order (`not checked`, `unchecked claims` and the notes go to stderr; the
arrow line and the last line go to stdout, so a terminal may interleave them differently):

```text
cuprite:sensor_board@b: not checked: assumed, carry, correlated, erc:E10, erc:E11, ..
cuprite:sensor_board@b: unchecked claims: 7 require rows, 23 other rows, and 15 erc rows; none of them changes the exit code
cuprite:sensor_board@b -> .lithos/run/board/cuprite/sensor_board@b.board_netlist.lart
check: 0 error, 0 report; exit 0
```

- `not checked:` names the rules this build did not run on that board: the fifteen `erc:E<n>`
  rows that have no code yet, and the rows the board itself uses that cup reads and does not
  evaluate (`require`, `carry`, `mech`, `testpoint` and others). The list differs per board.
  A name on it is never a pass.
- `unchecked claims:` counts the `require` rows, the other listed rows and the `erc` rows. It
  does not change the exit code.
- `<board> -> <path>` is the netlist just written under `.lithos/run/`; the run cache is not
  committed.
- `check: <n> error, 0 report; exit <c>` ends every run.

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

## --deny-unchecked

Without the flag the lists above never change the exit code. With it (decision
[N14-L502](spec/DECISIONS.md#n14-l502)), every board that reports an unchecked item is refused
as `M00129 unchecked_denied`, exit 1, naming the board and each item. The `erc` rows are
always among the items, so on this build `cup check --deny-unchecked` refuses every board and
writes nothing. It is for a future build in which the list can be empty; do not put it in a
script yet.

## A refused run leaves no netlist

Before it reads the boards, `cup check` removes the netlists an earlier run wrote for the
selected boards. A refused run (or a run with `--deny-unchecked`) therefore leaves none, and
`qz` then stops with `R26003 subject_unresolved` until `cup check` succeeds again.

## Exit status

| Status | Meaning |
|---|---|
| 0 | the board or boards were read and the netlist written |
| 1 | an error in the board or the command line (including `M00129` and an unknown board name) |
| 2 | an environment problem: a file could not be read or written; repair and rerun |
| 3 | something this toolchain has not built (a form of the board, or `cup export`), or a toolchain defect |

Statuses 4 and 5 of the [exit classes](spec/lithos/10_tools/10_1_lithos_cli.md) are not returned by
`cup` today.

## What is not checked yet

- No electrical rule runs (the `erc:E<n>` rows); a board that passes `cup check` is a board
  whose structure was read, not a board that is safe to build.
- The part facets in the examples are fixtures with illustrative values, not vendor data.
- There is no export (`cup export` is refused), part pick or manufacturing output.
- The layout comparison covers only what its `not compared` list does not name.
