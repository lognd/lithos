### R25401 uncertainty_dropped
Status: stub

Rule: a `+/- auto` parameter returned into a plain result drops its bound (quartzite 10.1, D20, N14-Q299). Ruling D20.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn twice(x: A<fixed<i16, 11>> +/- auto) -> A<fixed<i32, 11>> { return 2 * x; }
```
Expected: `R25401 uncertainty_dropped` at `src/main.qz:1:71`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn twice(x: A<fixed<i16, 11>> +/- auto) -> A<fixed<i32, 11>> +/- auto { return 2 * x; }
```

Accept: summary `bound <= 0 A + 2 * e(x)`, `ferr 0 A`; the build report line is compared (`report_contains = ["2 * e(x)"]` if the case form admits it; else a `qz` test).

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
