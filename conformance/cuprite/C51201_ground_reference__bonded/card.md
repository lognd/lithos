Status: current

Rule: E12 (7.5, 7.7): refs joined by `bond` lines, directly or by a chain, are one ground; the net of a part on the far ref of a chain is not refused. A bond covers only the pair it names.

Refused, `C51201 ground_reference`: `bond gnd -> mid at a;` joins two of the three refs; `net n` reaches `mid` and `agnd` (src/board.cup)

Fix: `bond mid -> agnd at a;` (src/board.cup)
