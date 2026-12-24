Status: current

Rule: Pins (7.3, decision N14-M244): a pin of a part, or a role of a port of an instance, stands in at most one net, rail or reference of its scope. Written twice in the same one it counts once. In a `rail` line the pin after `from` counts as a member.

Refused, `C53146 pin_in_two_nets`: `r_load.p2` in `net sw` (line 12) and in `net gate` (line 13) (src/board.cup)

Fix: take `r_load.p2` out of `net gate` (src/board.cup)
