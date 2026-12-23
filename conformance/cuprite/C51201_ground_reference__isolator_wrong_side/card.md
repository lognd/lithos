Status: current

Rule: E12 (7.5, decision N14-L903): `u5.b` states `v_ref: gnd2`, held by `gnd_iso`; a net that also carries `b.i`, a pin of `gnd`, reads two grounds no `bond` joins. A `bond` at the isolating part is not offered as the fix: the net is moved to one side.

Refused, `C51201 ground_reference`: `net n2: push_pull { u5.b, b.i }` (src/board.cup)

Accepted: `net n1` on the `gnd` side and `net n2` with `c.i` on the `gnd_iso` side (src/board.cup)
