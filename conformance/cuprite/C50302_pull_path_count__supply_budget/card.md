Status: current

Rule: E3 (decision N14-C179): the pulls of an open-drain net, each drawing `v_oc.hi / r.lo` with the net held at 0 V, must not draw more from a rail than the `i` allowance of the weakest port feeding it. Two 3.4kohm pulls at 3.4V draw 1mA each, 2mA together, over a 1.9mA allowance (note `pull_supply_budget`).

Refused, `C50302 pull_path_count`: see `refuse/src/board.cup` (src/board.cup)

Fix: a port allowance of `i: 0mA..=2mA` (src/board.cup)
