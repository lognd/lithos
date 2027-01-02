Status: current

Rule: E14 and the generic class table (7.3, decision N14-C68): a bound (`>=`, `<=`) needs no tolerance, and a rated voltage `v: 16V` is a bound on the facet row (7.3).

Refused, `C51401 tolerance_missing`: `part c1: generic.capacitor { c: 100nF, v: 16V, size: 0402 }` (src/board.cup)

Fix: `part c1: generic.capacitor { c: >= 100nF, v: 16V, size: 0402 }` (src/board.cup)
