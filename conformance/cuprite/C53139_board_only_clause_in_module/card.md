Status: current

Rule: Two sides of one wire (7.3, rule e): `arbitrated_by`, `leak_allowed` and `assumed(..)` excuse something, so only the outermost side writes them. A receiver cannot excuse two outputs of the board that it does not see.

Refused, `C53139 board_only_clause_in_module`: `net d: inherited arbitrated_by quartzite:fw { din.sig, c.i }` in the module (src/board.cup)

Fix: the clause stands at the net of the board, or nowhere. (accept side, src/board.cup)
