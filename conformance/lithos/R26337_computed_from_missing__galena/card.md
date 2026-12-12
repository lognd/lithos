### A34. `R26337 computed_from_missing`
- Bug class: A galena v carry published without its `computed_from` field.
- Evidence: (no mined commit; rule from 6.10 and CANON K36).
- Naive galena (`refuse/src/main.gln`):
```galena
carry regmap = regs.schema();   // published by a producer that omits computed_from
```
- Expected: `R26337 computed_from_missing`, layer kernel carry envelope (CANON K36), emitter `kernel(ledger_join)`, at `src/main.gln:1:1`.
- Correct galena (`accept/src/main.gln`):
```galena
carry regmap = regs.schema();   // producer attests computed_from: [] (authored literals, CANON K36)
```
- Why better: Every v carry says what it was computed from, so a downstream proof knows when it went stale.
- Test stanza (`conformance/lithos/R26337_computed_from_missing__galena/expect.toml`):
```toml
schema = 1
code = "R26337"
slug = "computed_from_missing"
emitter = "kernel(ledger_join)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:1"
message_contains = ["computed_from", "regmap"]
witness = {}
[accept]
allow = []
```
