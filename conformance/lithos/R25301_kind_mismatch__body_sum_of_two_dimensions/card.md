### R25301 kind_mismatch
Status: stub

Rule: a `+` of two numbers of different dimension in a `fn` body (quartzite 7.1, D17, N14-Q296). Ruling D17.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn mix(i: A<fixed<i16, 11>>, v: V<fixed<i16, 11>>) -> fixed<i32, 11> { i + v }
```
Expected: `R25301 kind_mismatch` at `src/main.qz:1:72`.

Accepted source (`accept/src/main.qz`):
```quartzite
const v_ref: V<fixed<i16, 10>> = 24V;
fn mix(i: A<fixed<i16, 11>>, v: V<fixed<i16, 11>>) -> A<fixed<i32, 11>> { (i * (v / v_ref)).to(A<fixed<i32, 11>>, .round) }
```

The refusal is at the sum. Accept: `v / v_ref` is a ratio and `A * ratio` is `A`. The product is `-2^30..=2^30` (one word) at scale `2^-22 / 24`; to `2^-11` the ratio is `1/49152`, so the store is one `/~ 49152`, in `-21845..=21845`.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
