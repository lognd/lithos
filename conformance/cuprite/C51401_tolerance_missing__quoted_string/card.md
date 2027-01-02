Status: current

Rule: E14 and the generic class table (7.3, decision N14-C68): a quoted string is no quantity; a value is a number with a unit and a tolerance.

Refused, `C51401 tolerance_missing`: `part r1: generic.resistor { r: "4.7k", size: 0402 }` (src/board.cup)

Fix: `part r1: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup)
