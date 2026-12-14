Status: current

Rule: Gate-driver facts (7.3, Faults): an `enable_pulse` recovery low time lies inside the facet `t_rst` band, `8us..=40us` on `drv8323rs`; a longer low time is a sleep entry.

Refused, `C53727 recovery_pulse_out_of_band`: `recovery: enable_pulse(50us)` on `inst br = std.half_bridges(..)` (src/board.cup)

Fix: `recovery: enable_pulse(20us)` on `inst br = std.half_bridges(..)` (src/board.cup)
