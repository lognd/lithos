Status: current

Rule: `boot` fields (7.3, decision N14-C66): `mode`, `debug` and `reset` are all required; a part with no boot pin and no boot option word writes `mode: fixed -> .flash`, and an AVR programs over `.isp`.

Refused, `C53117 boot_incomplete`: `boot u3 { reset: u3.pb3 }` (src/board.cup)

Fix: `boot u3 { mode: fixed -> .flash, debug: isp, reset: u3.pb3 }` (src/board.cup)
