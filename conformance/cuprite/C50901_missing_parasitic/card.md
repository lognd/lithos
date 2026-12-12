Status: current

Rule: E9 (v0.5): every check that needs a parasitic has it declared or derived from `pcb_extract`; the E10 rise time of `sda1` needs its bus capacitance.

Refused, `C50901 missing_parasitic`: `net sda1: open_drain { u2.sda as i2c1.sda, u3.sda, r_sda.p2 }` (src/board.cup)

Fix: `parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }` (src/board.cup)
