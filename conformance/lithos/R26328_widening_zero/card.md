### A30. `R26328 widening_zero`
- Bug class: A hand-authored zero-width term passed off as exact.
- Evidence: (no mined commit; rule from 6.4, Terms the lowering adds, and CANON K9).
- Naive galena (`refuse/src/main.gln`):
```galena
unmodelled q_eps { q_round: add_out on i_d = band(0..=0) source("no rounding") retire: proof }
```
- Expected: `R26328 widening_zero`, layer term band check (CANON K9 exact rule), emitter `kernel(relation_check)`, at `src/main.gln:1:46`.
- Correct galena (`accept/src/main.gln`):
```galena
unmodelled q_eps { q_round: add_out on i_d = exact source(proof(q_round_bound)) retire: proof }   // zero width only through a Proof@1
```
- Why better: Zero width is legal only when a proof derives it; an authored zero is the classic optimistic error band.
- Test stanza (`conformance/lithos/R26328_widening_zero/expect.toml`):
```toml
schema = 1
code = "R26328"
slug = "widening_zero"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 4
[[refuse]]
at = "src/main.gln:1:46"
message_contains = ["q_round", "zero"]
witness = {}
[accept]
allow = []
```
