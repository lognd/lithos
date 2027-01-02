Status: current

Rule: E14: every value has a unit and a tolerance; no free-form strings.

Refused, `C51401 tolerance_missing`: `part r1: generic.resistor { r: "2.2k", size: 0402 }` (src/board.cup)

Fix: `part r1: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup)
