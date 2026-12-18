Status: current

Rule: E12 (7.5, decision N14-L508): a `rail` is not read; its return is E4 and the E5 solve. A part whose two supply pins sit on two rails and whose grounds sit in two unbonded refs is not refused for the rails alone.

Refused, `C51201 ground_reference`: `net n: analog { u5.a, u5.b }` reaches `gnd` (u5.gnd1) and `gnd_iso` (u5.gnd2) with no `bond` (src/board.cup)

Fix: `bond gnd -> gnd_iso at u5;` (src/board.cup)
