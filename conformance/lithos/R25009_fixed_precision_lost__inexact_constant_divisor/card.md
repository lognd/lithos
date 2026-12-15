### R25009 fixed_precision_lost
Status: stub

Rule: a bare `/` by a constant that is not exact (`sqrt(3)`, 7.1) has no exact reciprocal (quartzite 3.1, 8.1, D16 item 5, N14-Q295). Refuse: `x / sqrt(3)`. Accept: the constant enters through `.to(T, <rounding>)`, rounded once. Ruling D16.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn beta(x: A<fixed<i16, 11>>) -> A<fixed<i16, 11>> { (x / sqrt(3)).to(A<fixed<i16, 11>>, .round) }
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:1:59`.

Accepted source (`accept/src/main.qz`):
```quartzite
const inv_sqrt3: fixed<i32, 31> = (1 / sqrt(3)).to(fixed<i32, 31>, .round);
fn beta(x: A<fixed<i16, 11>>) -> A<fixed<i16, 11>> { (x * inv_sqrt3).to(A<fixed<i16, 11>>, .round) }
```

Accept: the constant is `1239850262` (`2^31 / sqrt(3) = 1239850262.25..`); the product is two words (D18), shifted by 31.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
