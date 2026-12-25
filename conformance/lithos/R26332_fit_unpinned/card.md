### A32. `R26332 fit_unpinned`
- Bug class: A plant lowering that reads whatever fit is current.
- Evidence: (no mined commit; rule from 6.4, Plant-solver lowering, and CANON K7).
- Naive galena (`refuse/src/main.gln`):
```galena
lower plant(cuprite:esc_f.drive_a) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
```
- Expected: `R26332 fit_unpinned`, layer carry read check (CANON K7), emitter `kernel(carry_io)`, at `src/main.gln:1:13`.
- Correct galena (`accept/src/main.gln`):
```galena
lower plant(cuprite:esc_f@r1.drive_a#fit=2) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)
```
- Why better: A rig built against an unpinned fit changes when someone re-identifies the motor; pinning makes the change one reviewed line.
- Test stanza (`conformance/lithos/R26332_fit_unpinned/expect.toml`):
```toml
schema = 1
code = "R26332"
slug = "fit_unpinned"
emitter = "kernel(carry_io)"
stage = 2
emitter_stage = 1
[[refuse]]
at = "src/main.gln:1:13"
message_contains = ["#fit"]
witness = {}
[accept]
allow = []
```
