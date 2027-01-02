Status: current

Rule: Two sides of one wire (7.3, rule d): after `from` a role of an instance stands for what feeds the wire inside. In `drop` the net is `inherited` and holds no `power_out` pin, so nothing says what feeds it.

Refused, `C50401 supply_back_fed`: `rail vl from s.o.vin { l1.vdd }` (src/board.cup)

Fix: the module names the source: `rail b from r.p2 { o.vin }`. (accept side, src/board.cup)
