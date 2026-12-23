Status: current

Rule: E12 (7.5, decision N14-L903, amending N14-L508): E12 reads the members of a `rail` as it reads those of a net. A rail whose members `a.vdd` and `b.vdd` sit in parts that reference `gnd` and `agnd`, with no `bond` between them, is refused.

Refused, `C51201 ground_reference`: `rail v3v3 from j1.vin { a.vdd, b.vdd }` (src/board.cup)

Fix: `bond gnd -> agnd at a;` (src/board.cup)
