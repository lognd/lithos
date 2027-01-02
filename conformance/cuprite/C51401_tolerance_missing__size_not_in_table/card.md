Status: current

Rule: E14 and the generic class table (7.3, decision N14-C68): a `size` is a row of `std.tables.eia_size`; `0999` is not one.

Refused, `C51401 tolerance_missing`: `part r1: generic.resistor { r: 2.2kohm +/- 1%, size: 0999 }` (src/board.cup)

Fix: `part r1: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup)
