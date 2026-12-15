# case: conformance/cuprite/C53817_one_shot_row_missing__port_unloaded/
Status: current

Rule: CU-B7 (7.3, decision N14-C139): the board authors one `require one_shot <inst>` row per `std.one_shot` instance, and a port of proto `OneShot.out` is legal only as the `load` of one.

Refused, `C53817 one_shot_row_missing`: `port pyro2: OneShot.out` loading no instance (src/board.cup)

Fix: the accept source (src/board.cup)
