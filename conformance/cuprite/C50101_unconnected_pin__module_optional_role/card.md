Status: current

Rule: Two sides of one wire (7.3, rule a): `gnd` of a `Signal` port is optional (7.6), but `gated` uses it, so the scope outside owes it too.

Refused, `C50101 unconnected_pin`: `inst ch = gated();` with `ch.din.gnd` in no net (src/board.cup)

Fix: `ref gnd: ground { vin.gnd, ch.sup.gnd, ch.din.gnd }`. (accept side, src/board.cup)
