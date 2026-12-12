Status: current

Rule: E11 (v0.5): each port's IO standard, read from galena's `interface` carry, is legal at its bank's VCCIO; `LVCMOS33` is not legal on a 1.8 V bank.

Refused, `C51102 io_standard_illegal`: `interface = { writer = "galena:top", ports = { led = { dir = "out", io_standard = "LVCMOS33" } } }` (carries/carries.toml)

Fix: `interface = { writer = "galena:top", ports = { led = { dir = "out", io_standard = "LVCMOS18" } } }` (carries/carries.toml)
