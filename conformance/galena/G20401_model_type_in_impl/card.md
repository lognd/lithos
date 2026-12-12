# A42. `G20401 model_type_in_impl`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A42. `G20401 model_type_in_impl``.

- Bug class: A model-only type (an abstract bounded list) used in synthesizable logic.
- Evidence: (no mined commit; rule from 6.4, Model types)
- Naive galena (`refuse/src/main.gln`):
```galena
module hist(x: u8, q: out u8) on sys {
    impl { state last: list<u8, 4> = []; q = x; }
}
```
- Expected: `G20401 model_type_in_impl`, layer galena stage 2 (model types), emitter `galena`, at `src/main.gln:2:24`.
- Correct galena (`accept/src/main.gln`):
```galena
module hist(x: u8, q: out u8) on sys {
    impl { state last: [4]u8 = [0, 0, 0, 0]; q = x; }
}
```
- Why better: A `list` has no fixed hardware shape; the impl writes the array it means, so the register count is visible in the source and the build report.
