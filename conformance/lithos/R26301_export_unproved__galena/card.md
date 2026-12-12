### A90. `R26301 export_unproved`
- Bug class: A `min_gap` spacing obligation exported by a pulse synchronizer that nothing proves.
- Evidence: (no mined commit; rule from 6.7, `pulse_sync` row, and 6.10)
- Naive galena (`refuse/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group, min_gap: 5cycles);   // exported to the source side
}
```
- Fixtures: the fabric fixture; no carry in `refuse/` proves the export; `accept/carries/carries.toml` holds a `proofs` key whose one `proved` record, from the source design `galena:kick_src` (a prover the workspace does not hold), proves `galena:<design>.kick_x.min_gap` (no `Proof@1` file, lithos 11.11), and `src/main.gln` is unchanged.
- Expected: `R26301 export_unproved`, layer kernel ledger join, emitter `kernel(ledger_join)`, at `src/main.gln:2:67`.
- Correct galena (`accept/src/main.gln`):
```galena
module kick_x(kick: bool at cap, kick_s: out bool) on sys {
    kick_s = pulse_sync#(stages: 2, dst: sys)(kick, reset: group, min_gap: 5cycles);   // proved by the source design (the accept `proofs` key)
}
```
- Why better: An export is a debt with a named prover; the join refuses it until that prover returns a proof, so a spacing assumption never passes for free.
- Test stanza (`conformance/lithos/R26301_export_unproved__galena/expect.toml`):
```toml
schema = 1
code = "R26301"
slug = "export_unproved"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 7
[[refuse]]
at = "src/main.gln:2:67"
message_contains = ["min_gap", "kick_x"]
witness = {}
[accept]
allow = []
```
