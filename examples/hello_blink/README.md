# hello_blink

The smallest board and firmware that blink an LED: a template to copy.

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

`cup check` forms the netlist under `.lithos/run/` (not committed) and ends `check: 0 error, 0 report; exit 0`;
`qz check` and `qz build` end the same way, and `build` writes the ELF under `derived/quartzite/blink/`.

## What is not checked

`cup check` runs no electrical rule check (it names the rows it skipped). Nothing here runs the image:
the emulator has no pin, timer or interrupt model, so no claim is made that the LED blinks. The build hash in
`lithos.toml` is a placeholder.

## Tests

`blink/tests/` holds `blink_toggles` (the LED rises 2 or 3 times in 2 s) and `blink_period` (it falls 4 or 5 times in
5 s). `qz check` reads them; `qz test` reports them `not executed` and exits 3, because the emulator does not yet run
timers or pins. The negative test `led_contention` is in `board/blink_board.cup`: two push-pull drivers on one net
must be refused as `C50301 driver_contention`. `cup check` lists `test` among the rows it does not evaluate.

## How it was refined

`refinement/README.md` lists the drafts of `blink.qz`: step 1 starts with a generous `budget 100us` and a slow
watchdog; step 2 tightens the budget; the live file tightens the watchdog. It also lists the ways to break the
example on purpose (a misspelt pin, a deleted budget, a second driver) with the output each gives. Supervision
cannot be omitted at any step: a program with an `every` task and no `supervise` root is refused as
`Q37202 decision_watchdog_missing`.
