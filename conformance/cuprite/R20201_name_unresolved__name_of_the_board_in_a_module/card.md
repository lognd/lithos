Status: current

Rule: Names in a module (7.3): what an entry or a clause of a module names is declared in that module. A name that only the board has is refused, or the block would mean another thing on each board.

Refused, `R20201 name_unresolved`: `testpoint tp: Probe { net: s, .. }` in `led`, where `s` is a net of the board (src/board.cup)

Fix: `net: x`, the net of the module. (accept side, src/board.cup)
