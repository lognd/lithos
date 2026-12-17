Status: current

Rule: E3 (decision N14-C176, amending N14-C168): an open-drain net has at least one pull path; zero pulls are refused. Several pulls in parallel are legal while every limit that can be computed from declared facts holds: the strongest combined pull must not exceed any open-drain driver's `iol` at its `vol_max`. A net with two pulls or more whose limit is not computable from declared facts is refused by name (note `pull_sink_limit`). The supply budget (decision N14-C179: the pulls against the `i` allowance of the weakest feeding port) and the rise time (against the bus `rise_time_max`, refused `C51002 bus_rise_time_slow`) are computed too; a net with two pulls or more whose fact is missing is refused by name (notes `pull_supply_budget`, `pull_rise_time`). Named unchecked: `pull_path` (a connector or port member, whose pull may be on the mated board) and, once per board, a limit no member states.

Refused, `C50302 pull_path_count`: `net n: open_drain { d.o, c.i }` (src/board.cup)

Fix: two pulls whose sink limit is provable: `part d: fx_od_sink;`, `part r_p1: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }`, `part r_p2: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }`, `rail v3v3 from j1.vin { r_p1.p1, r_p2.p1 }`, `net n: open_drain { d.o, c.i, r_p1.p2, r_p2.p2 }` (src/board.cup)
