Status: current

Rule: Two sides of one wire (7.3, rule e): a ground is always low, so it cannot hold a net that is off at a high level. The P-channel FET in `highside` is off at a high gate; tied to ground it is on, always.

Refused, `C50201 undriven_input`: `ref gnd: ground { .., m.on.sig }`, and `safe(off: high)` in the module (src/board.cup)

Fix: a net that somebody drives. (accept side, src/board.cup)
