### R25401 uncertainty_dropped
Status: current

Rule: a `+/- auto` parameter returned into a plain result drops its bound (quartzite 10.1, D20, N14-Q299). Ruling D20.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn twice(x: A<fixed<i16, frac: 11>> +/- auto) -> A<fixed<i32, frac: 11>> { return 2 * x; }
```
Expected: `R25401 uncertainty_dropped` at `src/main.qz:1:83`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn twice(x: A<fixed<i16, frac: 11>> +/- auto) -> A<fixed<i32, frac: 11>> +/- auto { return 2 * x; }
```

Accept: summary `bound <= 0 A + 2 * e(x)`, `ferr 0 A`; the build report line is compared (`report_contains = ["2 * e(x)"]` if the case form admits it; else a `qz` test).
