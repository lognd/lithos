Status: current

Rule: E12 (7.5, decision N14-L903): a part states `v_ref: <ground pin>` and every pin of it is read against the ground ref that holds that pin; a pin row `v_ref` overrides it. An isolator with a `v_ref` per pin or one for the part is read per pin and refused nothing on a net that stays on one side.

Refused, `C51201 ground_reference`: `net n2: push_pull { u5.b, c.i }` with `v_ref: gnd1` on the part (facet `fx_iso_p`) reads `u5.b` against `gnd` and `c.i` is in `gnd_iso` (src/board.cup)

Accepted: the same `net n2: push_pull { u5.b, c.i }` with `v_ref: gnd2` on pin `b` (facet `fx_iso_v`): `u5.b` is read against `gnd_iso`, as `c.i` is (src/board.cup)
