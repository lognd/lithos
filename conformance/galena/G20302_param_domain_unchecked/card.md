# A114. `G20302 param_domain_unchecked`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A114. `G20302 param_domain_unchecked``.

- Bug class: A parameter domain too large to enumerate whose body the interval engine cannot check, so a corner of the domain is never checked.
- Evidence: (no mined commit; rule from 6.2, Parameter domains, and CANON K80 clause 17; decision N14-L53).
- Naive galena (`refuse/src/main.gln`):
```galena
module pick#(n: pos where n in 1..=2_000_000)(lanes: [n]u8, q: out u8) on sys {
    q = lanes[(n * n) % 97];                  // an index in 0..=96; out of range for some n below 97
}
```
- Expected: `G20302 param_domain_unchecked`, layer galena stage 2 (parameter domains), emitter `galena`, at `src/main.gln:1:14`.
- Correct galena (`accept/src/main.gln`):
```galena
module pick#(n: pos where n in 97..=2_000_000)(lanes: [n]u8, q: out u8) on sys {
    q = lanes[(n * n) % 97];                  // index in 0..=96, below every n of the domain
}
```
- Why better: The 2_000_000 values exceed `elab_steps` (std 1_000_000), so the body is checked by the interval engine; with `n` from 1 it cannot show the index is below `n`, and the build says so instead of checking the first million values and passing the rest. From 97 the interval `0..=96` is below every `n`, so the engine closes it.
