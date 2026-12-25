# adc_batt

A battery-voltage read: a divider on the board, an ADC channel in the firmware, one task that reads it under a watchdog.
This is the second program of the quartzite first programs, built as a workspace.

```
lithos.toml                     the only workspace manifest
board/adc_batt.cup              the board: blinky's board plus a sense_chain (divider, then adc1 channel 1 on u2.pa0)
adc_batt/adc_batt.qz            the firmware: claim the ADC, claim the sensor from the chain, read it every 1 s
pkgs/                           vendored packages, unchanged from blinky
```

## Run it

From this directory, after `cargo build -p cup -p qz` at the repository root:

```
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

`cup check` writes the board netlist the firmware imports; run it first and again after editing the board.
`qz check` prints the `sense batt_chain` line and ends `check: 0 error, 0 report; exit 0`; `build` writes the ELF
under `derived/quartzite/adc_batt/` (not committed).

## What is checked today

- The firmware names `board.batt_chain`, the `sense_chain` of the board; a bare net name is not in scope
  (`R20201 name_unresolved`).
- The ADC claim, the sensor bandwidth and the alias margin are computed and printed by `qz check`.

## What is not checked today

- No simulation test: the emulator has no ADC or plant model, so a test could not observe a read.
- The divider resistors are unpicked generic parts with stated bands; the part facets under `pkgs/` are fixtures
  with illustrative values, not vendor data.
- `cup check` runs no electrical rule check; it names the rows it did not check.
