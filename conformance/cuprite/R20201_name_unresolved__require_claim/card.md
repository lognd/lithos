Status: current

Rule: Obligation rows (cuprite 7.3a): the bare words of a `require` claim are names the board declares (parts, ports, nets, rails, refs, chains, modes, axes, instances); a word after a dot, a call and a named argument are not names. The case reads `limit`, which nothing declares.

Refused, `R20201 name_unresolved`: `require hot_ok: j1.temp <= limit.max;` (src/board.cup)

Fix: read the declared part `j1` (src/board.cup)
