Status: current

Rule: Declared references (7.20, Export rules R7, decision N14-C149): `parts` fixes the reference of a named instance; a key that names a real instance with a valid reference (a prefix followed by a number) is accepted, and two instances with one reference are refused.

Refused, `C53120 refdes_conflict`: `parts: { r1: "R12", r2: "R12" }` (src/board.cup)

Fix: `parts: { r1: "R12", r2: "R13" }` (src/board.cup)
