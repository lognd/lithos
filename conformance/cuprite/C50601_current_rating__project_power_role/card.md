Status: current

Rule: Rail load (7.6, 7.11, decision N14-C83): a project-proto `power` role on a port of the face its `from` names is a load member of its rail and adds the port's authored `i`.

Refused, `C50601 current_rating`: `part u1: fx_reg150;` (src/board.cup)

Fix: `port tap: Tap.supply { i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup)
