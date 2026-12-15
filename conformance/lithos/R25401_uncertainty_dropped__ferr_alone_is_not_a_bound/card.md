### R25401 uncertainty_dropped
Status: stub

Rule: accept-led: a rounding is the value's `.ferr` and no type-level bound, so a plain function that only rounds is no `R25401 uncertainty_dropped` (quartzite 10.1, D20, N14-Q299). The refuse file is the `fn_auto_into_plain_result` one under another name; the point is the accept. Ruling D20.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn twice(x: A<fixed<i16, 11>> +/- auto) -> A<fixed<i32, 11>> { return 2 * x; }
```
Expected: `R25401 uncertainty_dropped` at `src/main.qz:1:71`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn half(x: A<fixed<i16, 11>>) -> A<fixed<i16, 11>> { return (x / 2).to(A<fixed<i16, 11>>, .round); }
```

Accept: no `+/-` anywhere, the rounding is `.ferr` only: summary `ferr 0.000244140625 A (0.5 lsb)`, no `R25401 uncertainty_dropped`. (`x / 2` has scale `2^-12`; to `2^-11` is a shift of 1.)

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
