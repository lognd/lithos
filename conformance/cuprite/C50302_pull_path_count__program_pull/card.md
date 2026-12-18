Status: current

Rule: E3 pull paths (7.3 `af`, decision N14-C70): a pin bound `as gpio.in_pu` counts the facet's internal pull-up outside `firmware_absent`; bound `as gpio.in` the net has no pull path.

Refused, `C50302 pull_path_count`: `net btn: open_drain { u2.pa0 as gpio.in, sw1.p1 }` (src/board.cup)

Fix: `net btn: open_drain { u2.pa0 as gpio.in_pu, sw1.p1 }` (src/board.cup)

Cli (red until CV1): a pull-up pin bound `as gpio.in_pu` is an internal pull only, so `cup check` on the accept board prints `erc:E3 unproved` naming `pull_case_axis` (decision N14-L595).
