### Q25304 int_runtime_slash
Status: current

Rule: a bare `/` whose divisor is a runtime value, on an integer or `fixed` dividend (quartzite 3.1, D16, N14-Q295). A bare `/` by an exact constant is no runtime division and is accepted. Ruling D16.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn ratio(u: V<fixed<i16, frac: 11>>, v: V<fixed<i16, frac: 11>>) -> fixed<i32, frac: 11> { u / v }
```
Expected: `Q25304 int_runtime_slash` at `src/main.qz:1:92`.

Accepted source (`accept/src/main.qz`):
```quartzite
const v_ref: V<fixed<i16, frac: 10>> = 24V;
fn ratio(u: V<fixed<i16, frac: 11>>) -> fixed<i16, frac: 13> { (1/2 + u / (2 * v_ref)).to(fixed<i16, frac: 13>, .round) }
```

The accept body: `u / 48V` has mantissa `-32768..=32767` at scale `2^-11 / 48`; `1/2` is `49152` there; to `2^-13` the ratio is `1/12`, so the store is `(49152 + m) /~ 12`, in `1365..=6827`.

Value vectors (to be written as `conformance/quartzite/_toolchain/e2e/body_const_slash/`, interpreter and emulator agree): the accept body on `u` in `{-32768, -1, 0, 1, 24576, 32767}`; expected stores `1365, 4096, 4096, 4096, 6144, 6827`.
