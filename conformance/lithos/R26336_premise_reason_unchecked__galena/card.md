### A37. `R26336 premise_reason_unchecked`
- Bug class: A `retire: premise(..)` whose reason is outside the CANON K10 list.
- Evidence: (no mined commit; rule from lithos 4.6 and CANON K10).
- Naive galena (`refuse/src/main.gln`):
```galena
// a test term on the rig excitation stimuli of the current loop declares retire: premise(too_risky): a name outside the CANON K10 list (a quoted string is refused at parse, R10201 syntax_unexpected)
```
- Expected: `R26336 premise_reason_unchecked`, layer kernel premise check (CANON K10), emitter `kernel(relation_check)`, at `src/main.gln:1:83`.
- Correct galena (`accept/src/main.gln`):
```galena
// the premise names a CANON K10 reason whose kernel check passes
```
- Why better: A premise reason is admitted only when the kernel can check it; free text is not evidence.
- Test stanza (`conformance/lithos/R26336_premise_reason_unchecked__galena/expect.toml`):
```toml
schema = 1
code = "R26336"
slug = "premise_reason_unchecked"
emitter = "kernel(relation_check)"
stage = 2
emitter_stage = 6
[[refuse]]
at = "src/main.gln:1:83"
message_contains = ["premise", "reason"]
witness = {}
[accept]
allow = []
```
