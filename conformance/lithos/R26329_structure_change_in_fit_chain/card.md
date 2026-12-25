### A31. `R26329 structure_change_in_fit_chain`
- Bug class: A new plant mode set read under an old `#fit` chain.
- Evidence: (no mined commit; rule from 6.4, Plant-solver lowering, and CANON K1, K7).
- Naive galena (`refuse/src/main.gln`):
```galena
lower plant(cuprite:esc_f.drive_a#fit=3) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)   // fit 3 adds the chopper modes
```
- Fixtures: `Fit@1` generation 3 of `cuprite:esc_f.drive_a.fit` with a mode set that differs from generation 2.
- Expected: `R26329 structure_change_in_fit_chain`, layer fit chain check (CANON K1, K7), emitter `kernel(ledger_join)`, at `src/main.gln:1:34`.
- Correct galena (`accept/src/main.gln`):
```galena
lower plant(cuprite:esc_f.drive_brake#fit=1) as solver#(ts: 500ns, num: fixed<i23, frac: 18>, schedule: serial(macs: 2), modes: table)   // new structure = new subject
```
- Why better: A fit can tighten numbers inside a fixed structure; a structural change is a new plant, so old evidence cannot silently carry over.
- Test stanza (`conformance/lithos/R26329_structure_change_in_fit_chain/expect.toml`):
```toml
schema = 1
code = "R26329"
slug = "structure_change_in_fit_chain"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 4
[[refuse]]
at = "src/main.gln:1:34"
message_contains = ["mode set", "subject"]
witness = {}
[accept]
allow = []
```
