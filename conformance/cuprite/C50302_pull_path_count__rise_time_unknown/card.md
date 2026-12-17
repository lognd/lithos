Status: current

Rule: E3 (decision N14-C179): a net whose controller states `rise_time_max` for its bus and that has two pulls or more is refused by name (note `pull_rise_time`) when a fact the rise time needs is not declared: here no `parasitic` row gives the bus capacitance. One pull passes and names `pull_rise_time` unchecked.

Refused, `C50302 pull_path_count`: see `refuse/src/board.cup` (src/board.cup)

Fix: `parasitic sda1 { c: 15pF..=40pF ~ uniform source "layout rule: i2c1 length_group <= 100mm" }` (src/board.cup)
