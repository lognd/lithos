### A36. `R26204 proof_hand_written`
- Bug class: A galena proof carry written into the tree by hand (outside the run cache, which every `lithos check` rebuilds).
- Evidence: (no mined commit; rule from 6.10 and CANON K33).
- Naive galena (`refuse/src/main.gln`):
```galena
// refuse/derived/galena/foc_current.proof.dead_time.lart written by hand: a Proof@1 file in the tree, outcome proved
```
- Expected: `R26204 proof_hand_written`, layer kernel re-derivation (CANON K33), emitter `kernel(ledger_join)`, at `src/main.gln:1:4`.
- Correct galena (`accept/src/main.gln`):
```galena
// no proof file in the tree: lithos check writes the proof to the run cache
```
- Why better: every `check` re-derives every proof; a file that only claims `proved` is refused.
- Test stanza (`conformance/lithos/R26204_proof_hand_written__galena/expect.toml`):
```toml
schema = 1
code = "R26204"
slug = "proof_hand_written"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:4"
message_contains = ["proof", "lithos check"]
witness = {}
[accept]
allow = []
```
