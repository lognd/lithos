Status: current

Rule: Reference check (7.7): one `terminate` statement per shield states each end, bonded to a reference or `open` with a reason.

Refused, `C53303 unterminated_shield`: `terminate c1.pair2.shield at p1 -> p1.shield;` (src/sense_harness.cup)

Fix: `terminate c1.pair2.shield at p1 -> p1.shield at p2 -> open(because: "single-end drain to the source chassis");` (src/sense_harness.cup)
