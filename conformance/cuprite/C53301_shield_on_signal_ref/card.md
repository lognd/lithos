Status: current

Rule: Reference check (7.7): a shield terminates to `chassis` or `pe` (here through the family `shield` position), never to a signal ground.

Refused, `C53301 shield_on_signal_ref`: `terminate c1.pair1.shield at p1 -> p1.gnd at p2 -> open(because: "single-end drain to the source chassis");` (src/sense_harness.cup)

Fix: `terminate c1.pair1.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");` (src/sense_harness.cup)
