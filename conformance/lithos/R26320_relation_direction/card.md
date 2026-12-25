### A27. `R26320 relation_direction`
- Bug class: A controller-side module that claims `encloses` (a plant-side relation).
- Evidence: (no mined commit; rule from 6.4, Tolerance refinement, rule R6, and CANON K34).
- Naive galena (`refuse/src/main.gln`):
```galena
module foc_current() on sys side controller {
    impl encloses model within(derived) { }   // ..
}
```
- Expected: `R26320 relation_direction`, layer relation check (CANON K34, side typing), emitter `kernel(relation_check)`, at `src/main.gln:2:10`.
- Correct galena (`accept/src/main.gln`):
```galena
module foc_current() on sys side controller {
    impl refines model within(derived) map { integ_q = acc_q.to(fixed<i20, frac: 12>, .check, .trunc) } { }   // ..
}
```
- Why better: A controller is checked as refining its model and a plant solver as enclosing its dynamics; mixing them inverts the soundness direction.
- Test stanza (`conformance/lithos/R26320_relation_direction/expect.toml`):
```toml
schema = 1
code = "R26320"
slug = "relation_direction"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 3
[[refuse]]
at = "src/main.gln:2:10"
message_contains = ["side controller", "refines"]
witness = {}
[accept]
allow = []
```
