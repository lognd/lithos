# hello_blink

The smallest board and firmware that `cup` and `qz` accept for a 500 ms LED toggle: checked, built and run on the
emulator as a scripted store trace, not run on hardware. A template to copy.

```
lithos.toml             the workspace manifest: members, toolchain, dependencies, policy ceiling
board/blink_board.cup   the board (cuprite): an MCU, an LED with its resistor, a supply port
blink/blink.qz          the firmware (quartzite): runtime, one task, supervision
blink/tests/            two simulation tests: blink_toggles, blink_period
refinement/             the firmware as it was refined, step by step (see its README)
pkgs/                   vendored packages (fixtures with illustrative values, not vendor data)
```

## Run it

From this directory, after `cargo build -p cup -p qz` at the repository root:

```
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

Run them from this directory (from the repository root they stop with `M00125 manifest_incomplete`), and run
`cup check` first: `qz` reads the netlist `cup check` writes, and without it stops with `R26003 subject_unresolved`.
`qz` ends a run it did not build with `qz: not built: ..` and exit 3, even when the summary line says `0 error`:
exit 3 is not success.

`cup check` forms the netlist under `.lithos/run/` (not committed) and ends `check: 0 error, 0 report; exit 0`;
`qz check` and `qz build` end the same way, and `build` writes the ELF under `derived/quartzite/blink/`.

## What runs

`cargo nextest run -p qz --test hello_blink_run` (from the repository root) builds this workspace's firmware, forms
the netlist from `board/blink_board.cup` in the test, and runs the image on the quartzite Thumb emulator against the
fixture part: reset, then 500 tick entries, one dispatch entry, 500 tick entries, one dispatch entry. The test
asserts that the store into the LED pin's port is `BSRR` (`0x4800_0018`) bit 5 at the first dispatch entry and bit 21
at the second, that no other entry stores into that port, and that every access lies in a region the build took.
That is a scripted-world trace of register stores, an estimate: loads read scripted words, the emulator models no
peripheral, so it shows no timing, no pin level and no LED, and nothing here has run on hardware.

## What is not checked

`cup check` runs no electrical rule check (it names the rows it skipped). The simulation tests in `blink/tests/`
are not executed (see Tests). The build hash in `lithos.toml` is a placeholder.

## Tests

`blink/tests/` holds `blink_toggles` (the LED rises 2 or 3 times in 2 s) and `blink_period` (it falls 4 or 5 times in
5 s). `qz check` reads them; `qz test` reports them `not executed` and exits 3, because no simulation world runs
them yet. The negative test `led_contention` is in `board/blink_board.cup`: two push-pull drivers on one net
must be refused as `C50301 driver_contention`. `cup check` lists `test` among the rows it does not evaluate.

## How it was refined

`refinement/README.md` lists the drafts of `blink.qz`: step 1 starts with a generous `budget 100us` and a slow
watchdog; step 2 tightens the budget; the live file tightens the watchdog. It also lists the ways to break the
example on purpose (a misspelt pin, a deleted budget, a second driver) with the output each gives. Supervision
cannot be omitted at any step: a program with an `every` task and no `supervise` root is refused as
`Q37202 decision_watchdog_missing`.
