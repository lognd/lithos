Status: current

Rule: E10 (7.5): the bound needs the `parasitic` capacitance of the net. With it, a 10kohm pull on a bus limit of 300ns is refused (`C51002 bus_rise_time_slow`). Without the `parasitic` row the bound is not computable: with one pull the board compiles and `pull_rise_time` is named as not checked (unproved, not a pass; tests/pull_rise.rs); with two pulls it is refused by name (`C50302 pull_path_count`, case `C50302_pull_path_count__rise_time_unknown`).
