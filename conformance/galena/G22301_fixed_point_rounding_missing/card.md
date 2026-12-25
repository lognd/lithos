# A1. `G22301 fixed_point_rounding_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A1. `G22301 fixed_point_rounding_missing``.

- Bug class: Narrowing a fixed-point value with an implicit rounding mode.
- Evidence: (no mined commit; rule from 6.2, No width inference).
- Naive galena (`refuse/src/main.gln`):
```galena
module scale(x: fixed<i15, frac: 12>, y: out fixed<i10, frac: 8>) on sys side controller {
    let acc = x * x;                          // fixed<i30, frac: 24>
    y = acc.to(fixed<i10, frac: 8>, .sat);                 // round argument missing
}
```
- Expected: `G22301 fixed_point_rounding_missing`, layer galena stage 2 (types), emitter `galena`, at `src/main.gln:3:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module scale(x: fixed<i15, frac: 12>, y: out fixed<i10, frac: 8>) on sys side controller {
    let acc = x * x;                          // fixed<i30, frac: 24>
    y = acc.to(fixed<i10, frac: 8>, .sat, .round_half_even);
}
```
- Why better: The rounding direction sets the DC bias of every narrowed sample; naming it makes the bias a reviewed choice instead of a tool default.
