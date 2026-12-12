# A24. `T50406 within_across_resampler`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A24. `T50406 within_across_resampler``.

- Bug class: A tolerance refinement claimed across a cosim resampler.
- Evidence: (no mined commit; rule from 6.4, Tolerance refinement, rule R4).
- Naive galena (`refuse/src/main.gln`):
```galena
impl refines model within(q_eps) map { i_d = cosim.resample(acc_d).si() } { }   // ..; compared across the resampler
```
- Expected: `T50406 within_across_resampler`, layer galena relation check (6.4 rule R4), emitter `galena`, at `src/main.gln:1:20`.
- Correct galena (`accept/src/main.gln`):
```galena
impl refines model within(q_eps) map { i_d = acc_d.si() } { }   // ..; compare at impl steps
```
- Why better: An eps measured through a resampler bounds the resampler, not the implementation.
