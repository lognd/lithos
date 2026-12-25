### Q25505 fixed_scales_mixed
Status: current

Rule: the operands of `max` and `min` need one scale (quartzite 3.1, D21, N14-Q300). Ruling D21.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn top(a: V<fixed<i16, frac: 11>>, b: V<fixed<i16, frac: 11>>) -> V<fixed<i32, frac: 12>> { return max(a, b / 2); }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:100`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn top(a: V<fixed<i16, frac: 11>>, b: V<fixed<i16, frac: 11>>, c: V<fixed<i16, frac: 11>>) -> V<fixed<i32, frac: 12>> { return max(a.to(V<fixed<i32, frac: 12>>), b / 2, -c / 2); }
```

Accept: operands `-65536..=65534`, `-32768..=32767`, `-32767..=32768` at `2^-12`; result `-32767..=65534`.

Value vectors (to be written as `conformance/quartzite/_toolchain/e2e/body_min_max/`): `(a, b, c) = (1, 4, -8) -> 8` (`a.to` is 2, `b / 2` keeps the mantissa 4, `-c / 2` is 8); `(-5, -3, 3) -> -3` (operands `-10, -3, -3`).
