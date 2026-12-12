### A33. `R26205 carry_cycle`
- Bug class: A galena register carry computed from a carry that depends on it.
- Evidence: (no mined commit; rule from 6.10 and CANON K36).
- Naive galena (`refuse/src/main.gln`):
```galena
carry t_after_valley: Register computed_from [cuprite:esc_f.i_a.duty_max_allowed] = 1.5us;   // duty_max_allowed lists board.t_after_valley
```
- Expected: `R26205 carry_cycle`, layer kernel carry graph (CANON K36), emitter `kernel(ledger_join)`, at `src/main.gln:1:32`.
- Correct galena (`accept/src/main.gln`):
```galena
carry t_after_valley: Register computed_from [] = 1.5us;   // the sampler offset is an authored literal
```
- Why better: A cycle in `computed_from` makes staleness undecidable; the graph is checked once, at publish.
- Test stanza (`conformance/lithos/R26205_carry_cycle__galena/expect.toml`):
```toml
schema = 1
code = "R26205"
slug = "carry_cycle"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:32"
message_contains = ["cycle", "t_after_valley"]
witness = {}
[accept]
allow = []
```
