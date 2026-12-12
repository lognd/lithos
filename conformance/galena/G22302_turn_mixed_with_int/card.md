# A2. `G22302 turn_mixed_with_int`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A2. `G22302 turn_mixed_with_int``.

- Bug class: Adding a plain integer to a wrapping angle.
- Evidence: (no mined commit; rule from 6.2, Types).
- Naive galena (`refuse/src/main.gln`):
```galena
module angle(theta: turn<16>, theta_ref: turn<16>, err: out dturn<16>) on sys side controller {
    err = theta - 3;                          // int mixed into a binary angle
}
```
- Expected: `G22302 turn_mixed_with_int`, layer galena stage 2 (types), emitter `galena`, at `src/main.gln:2:11`.
- Correct galena (`accept/src/main.gln`):
```galena
module angle(theta: turn<16>, theta_ref: turn<16>, err: out dturn<16>) on sys side controller {
    err = theta - theta_ref;                  // dturn<16>, wraps by definition
}
```
- Why better: An integer added to a binary angle silently means 3 LSB, not 3 degrees or 3 radians; only angle-typed operands make the unit explicit.
