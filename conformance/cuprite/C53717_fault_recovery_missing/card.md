Status: current

Rule: A latched fault needs a declared recovery.

Refused, `C53717 fault_recovery_missing`: `net nfault: analog { drv.nfault, mcu.pa3 as gpio.in }` (src/board.cup)

Fix: `recovery: .spi_clear` on `inst br = std.half_bridges(..)`, with `source "CLR_FLT write by task current"` after it (src/board.cup)
