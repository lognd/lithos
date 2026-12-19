# hello_blink

The smallest board and firmware that blink an LED: a template to copy.

```
lithos.toml             the workspace manifest: members, toolchain, dependencies, policy ceiling
board/blink_board.cup   the board (cuprite): an MCU, an LED with its resistor, a supply port
blink/blink.qz          the firmware (quartzite): runtime, one task, supervision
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
`lithos.toml` is a placeholder. Tests and a refinement log follow in later changes.
