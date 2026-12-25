### A28. `R26324 eps_unaccounted`
- Bug class: A tolerance with no unmodelled terms behind it.
- Evidence: (no mined commit; rule from 6.4, Tolerance refinement, rule R2).
- Naive galena (`refuse/src/main.gln`):
```galena
unmodelled q_eps { }
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..
```
- Expected: `R26324 eps_unaccounted`, layer relation check (6.4 rule R2), emitter `kernel(relation_check)`, at `src/main.gln:2:20`.
- Correct galena (`accept/src/main.gln`):
```galena
unmodelled q_eps { q_round: add_out on i_d = derived source("fixed<i15, frac: 12> lsb of acc_d") retire: proof }
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..
```
- Why better: Every tolerance is a list of named, sourced, retirable terms; an empty eps would be an unexplained number.
- Test stanza (`conformance/lithos/R26324_eps_unaccounted/expect.toml`):
```toml
schema = 1
code = "R26324"
slug = "eps_unaccounted"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 3
[[refuse]]
at = "src/main.gln:2:20"
message_contains = ["q_eps", "term"]
witness = {}
[accept]
allow = []
```
