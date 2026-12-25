# A25. `G70101 refines_counterexample` (fixed point)

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A25. `G70101 refines_counterexample` (fixed point)`.

- Bug class: The implementation narrows a mapped fixed-point value other than its model does, so the two disagree bit for bit.
- Evidence: (no mined commit; rule from 6.4, Relation row).
- Naive galena (`refuse/src/main.gln`):
```galena
impl refines model map { integ_q = acc_q.to(fixed<i20, frac: 12>, .check, .trunc) } { }   // ..; test `b2b` runs it at `twin(impl)`; the model's `step` narrows `integ_q` with `.round_half_even`
```
- Expected: `G70101 refines_counterexample`, layer galena stage 7 (refinement), emitter `galena`, at `src/main.gln:1:1`.
- Correct galena (`accept/src/main.gln`):
```galena
impl refines model map { integ_q = acc_q.to(fixed<i20, frac: 12>, .check, .round_half_even) } { }   // ..; the map narrows as the model's `step` does
```
- Why better: Fixed-point values at mapped points must match exactly; a mismatch is a real disagreement, not tolerance noise.
