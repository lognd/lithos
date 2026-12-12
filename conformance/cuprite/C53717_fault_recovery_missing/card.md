Status: current

Rule: A latched fault needs a declared recovery.

Refused, `C53717 fault_recovery_missing`: `net nfault: analog { drv.fault_out, mcu.pa3 }` (src/board.cup)

Fix: `fault_recovery drv: spi_clear source "CLR_FLT write by task current";` (src/board.cup)
