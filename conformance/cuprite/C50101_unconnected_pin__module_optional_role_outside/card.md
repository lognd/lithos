Status: current

Rule: Two sides of one wire (7.3, rule a): the board connects the optional role `ch.din.gnd`, and nothing in `gated` is on it.

Refused, `C50101 unconnected_pin`: `ref gnd: ground { .., ch.din.gnd }` with no `din.gnd` in the module (src/board.cup)

Fix: leave the role out on both sides, or use it on both. (accept side, src/board.cup)
