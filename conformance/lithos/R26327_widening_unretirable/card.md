### A29. `R26327 widening_unretirable`
- Bug class: A hand-authored term that claims `retire: closed(derived)`, a level only the plant-solver lowering can derive.
- Evidence: (no mined commit; rule from 6.4, Terms the lowering adds, and CANON K9, K10, K34).
- Naive galena (`refuse/src/main.gln`):
```galena
unmodelled sw_eps { intra: dyn on i_abc = band(0..=ts * slew.wc) source("step boundary") retire: closed(derived) }   // authored by hand
```
- Expected: `R26327 widening_unretirable`, layer term retire check (CANON K9, K10), emitter `kernel(relation_check)`, at `src/main.gln:1:98`.
- Correct galena (`accept/src/main.gln`):
```galena
unmodelled sw_eps { intra: dyn on i_abc = band(0..=ts * slew.wc) source("step boundary") retire: bench(dyno_article) }
```
- Why better: `closed(derived)` is reserved for the term the lowering derives itself; an authored term must name a retire level some run can reach, or it would sit in the debt forever.
- Test stanza (`conformance/lithos/R26327_widening_unretirable/expect.toml`):
```toml
schema = 1
code = "R26327"
slug = "widening_unretirable"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 4
[[refuse]]
at = "src/main.gln:1:98"
message_contains = ["retire", "intra", "closed(derived)"]
witness = {}
[accept]
allow = []
```
