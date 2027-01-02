Status: current

Rule: E14 and the generic class table (7.3, decision N14-C68): the nominal of a generic part (r, c, l) is written with its tolerance or as a bound; a literal with a unit and no tolerance is refused (ruling E14 option C).

Refused, `C51401 tolerance_missing`: `part r1: generic.resistor { r: 2.2kohm, size: 0402 }` (src/board.cup)

Fix: `part r1: generic.resistor { r: 2.2kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup)
