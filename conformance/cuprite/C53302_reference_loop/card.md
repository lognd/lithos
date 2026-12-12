Status: current

Rule: Reference check (7.7): two distinct bond paths between one pair of references are a loop, printed as a path, unless `assume(reference_loop, ..)` covers it.

Refused, `C53302 reference_loop`: `bond gnd -> chassis at mh2;` (src/board.cup)

Fix: delete the refused line
