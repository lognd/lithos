Status: current

Rule: Declared references (7.20, decision N14-C149): a reference is a prefix followed by a number (`R12`); any other text is refused.

Refused, `C53120 refdes_conflict`: `r1: "R1", r2: "Resistor"` (src/board.cup)

Fix: `r1: "R1", r2: "R2"` (src/board.cup)
