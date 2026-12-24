# blinky

A sensor board with an LED, and firmware that blinks it under a watchdog.

```
lithos.toml                     the only workspace manifest: members, toolchain, dependencies, policy ceilings
board/sensor_board.cup          the board (cuprite): parts, nets, rails, requirements
blinky/blinky.qz                the firmware (quartzite): runtime, one task, supervision
blinky/tests/blink_toggles.qz   a simulation test: 2 or 3 LED rises in 2 s (not run)
pkgs/                           vendored packages: chip facts for the firmware, part facets for the board
```

The members have no manifest: the name is the directory name and the product follows from
the source extensions.

## Run it

From this directory, after `cargo build -p cup -p qz` at the repository root:

```
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

`cup check` compiles the board and writes its netlist under `.lithos/run/` (not committed),
which the firmware imports; run it again after editing the board. It also prints a `not checked:`
line, an `unchecked claims:` line (`7 require rows, 23 other rows, and N erc rows; none of them changes the exit
code`; the erc count falls as rules are built, so yours may differ from any transcript) and the line `check: 0 error, 0 report; exit 0`; see [Using cup](../../docs/using_cup.md). `qz` reports `0 error` and
exit 0. `build` writes the ELF, its lowered form and an annotation
file under `derived/quartzite/blinky/` (not committed).

## Reading the runtime block

The `runtime { .. }` block of `blinky/blinky.qz` says what the generated runtime may use
(quartzite 20.4). Three entries look odd at first:

- `board.spare(0)` .. `board.spare(3)`: spare interrupt vectors of the board, a pool for the dispatcher;
  the first n are used for the n derived task levels.
- `board.sram1.static`: the part of the `sram1` region reserved for task frames and stored state.
- `board.sram1[0x7000..0x8000]`: the stack, as an address range. `a..b` is half-open: the bytes
  `0x7000` to `0x7fff`, the upper end excluded (the same spelling as intervals, lithos 3.4;
  the placement rule is quartzite s24).

`startup 1.5s` on the `supervise` line is the time the watchdog allows from reset to the first
kick (quartzite 21.4).

## What is checked today

`qz check` refuses, for example:

- a syntax error in the program or in a test file (`R10201 syntax_unexpected`);
- a name the program does not have in scope (`R20201 name_unresolved`);
- more waivers than `policy { waivers: .. }` allows (`R26344 waiver_ceiling_exceeded`).

## What is not checked today

- `cup check` forms the netlist and runs no electrical rule check: it names the rows it did not
  check (`require`, `test`, `mech` and others).
- The part facets under `pkgs/` are fixtures with illustrative values, not vendor data.
- The test is parsed, never run: `qz test` reads the test, runs nothing and ends `tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 1`, with the test named and the reason, exit 3 (the emulator has no pin, timer, interrupt or plant model). It is counted as not executed, never as passed.
- `build` prints the checks it does not run, among them timing analysis, stack bounds, the lock
  file and package hashes. The build hash in `lithos.toml` is a placeholder.

A number in parentheses in a comment of `blinky.qz` or in a message, such as `(20.4)` or
`(21.4)`, is a section of the quartzite specification under `docs/spec/quartzite/`; see
"Diagnostics" in [Using qz](../../docs/using_qz.md).
