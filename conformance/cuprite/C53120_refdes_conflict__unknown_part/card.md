Status: current

Rule: Declared references (7.20, decision N14-C149): a `parts` key names an exported component (a placed part, a testpoint, a part of an `inst`); a key that names none is refused.

Refused, `C53120 refdes_conflict`: `r1: "R1", r9: "R2"` (src/board.cup)

Fix: `r1: "R1", r2: "R2"` (src/board.cup)
