Status: current

Rule: Gate-driver facts (7.3, Faults): an `enable_pulse` recovery low time lies inside the facet `t_rst` band, `8us..=40us` on `drv8323rs`; a longer low time is a sleep entry.

Refused, `C53727 recovery_pulse_out_of_band`: `fault_recovery drv: enable_pulse(50us) source "ENABLE low pulse by task current";` (src/board.cup)

Fix: `fault_recovery drv: enable_pulse(20us) source "ENABLE low pulse by task current";` (src/board.cup)
