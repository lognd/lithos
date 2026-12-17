Status: current

Rule: E3 (decision N14-C179): with two pulls or more, a port that feeds the rail and states no `i` allowance leaves the supply budget not computable and the net is refused by name (note `pull_supply_budget`); one pull passes and names `pull_supply_budget` unchecked.

Refused, `C50302 pull_path_count`: see `refuse/src/board.cup` (src/board.cup)

Fix: state `i: 0mA..=200mA` on the port (src/board.cup)
