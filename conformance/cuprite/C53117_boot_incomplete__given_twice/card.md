Status: current

Rule: What only the board says (7.3): one `boot` record for each part. It stands in the scope that holds the part, or further out by the path of the part, so that the scope that knows the loader can write it.

Refused, `C53117 boot_incomplete`: `boot u3 { .. }` in `core` and `boot m.u3 { .. }` in the board (src/board.cup)

Fix: one of them. (accept side, src/board.cup)
