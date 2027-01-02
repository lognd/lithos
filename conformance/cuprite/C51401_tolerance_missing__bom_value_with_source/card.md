Status: current

Rule: E14 and the generic class table (7.3, decision N14-C68): a value copied from a BOM is written with the tolerance the author assumes, and a `source` that says so (E14).

Refused, `C51401 tolerance_missing`: `part r1: generic.resistor { r: "10k", size: 0603 } source "BOM r3"` (src/board.cup)

Fix: `part r1: generic.resistor { r: 10kohm +/- 5%, size: 0603 } source "BOM r3"` (src/board.cup)
