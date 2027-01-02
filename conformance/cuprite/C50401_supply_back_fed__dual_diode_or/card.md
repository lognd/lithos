Status: current

Rule: Diode-OR (7.3, decision N14-C79): a common cathode feeds a rail once per element whose anode is on a rail; `from d1.k` names one source where two feed, `from [d1.k]` is the diode-OR.

Refused, `C50401 supply_back_fed`: `rail v5 from d1.k { u1.vdd }` (src/board.cup)

Fix: `rail v5 from [d1.k] { u1.vdd }` (src/board.cup)
