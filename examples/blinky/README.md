# blinky

A sensor board with an LED, and firmware that blinks it under a watchdog.

```
lithos.toml                     the only workspace manifest: members, toolchain, dependencies
board/sensor_board.cup          the board (cuprite): parts, nets, rails, requirements
blinky/blinky.qz                the firmware (quartzite): runtime, one task, supervision
blinky/tests/blink_toggles.qz   a simulation test: 2 or 3 LED rises in 2 s
pkgs/lib.arm, pkgs/lib.st       vendored chip facts, each a package with its own lithos.toml
derived/cuprite/                the board netlist the firmware imports
```

The members have no manifest: the name is the directory name and the product follows from
the source extensions.

## Run it

From this directory, after `cargo build -p qz` at the repository root:

```
../../target/debug/qz check
../../target/debug/qz build
```

Both report `0 error` and exit 0. `build` writes the ELF, its lowered form and an annotation
file under `derived/quartzite/blinky/` (not committed).

## What is checked today

`qz check` refuses, for example:

- a syntax error in the program or in a test file (`R10201 syntax_unexpected`);
- a name the program does not have in scope (`R20201 name_unresolved`);
- more waivers than `policy { waivers: .. }` allows (`R26344 waiver_ceiling_exceeded`).

## What is not checked today

- `board/sensor_board.cup` is not read: `qz` has no board compiler. The firmware reads the
  committed netlist in `derived/cuprite/`, which was written by hand, so an edit to the board
  changes nothing.
- The test is parsed, never run: `qz test` is not built (exit 3). A wrong expectation passes.
- The `expires:` date of an assumption is not compared with today. The `because:` and
  `expires:` strings in `blinky.qz` are placeholders; write real ones in your project.
- `build` prints the checks it does not run, among them timing analysis, stack bounds, the lock
  file and package hashes. The build hash in `lithos.toml` is a placeholder.
