### Q25505 fixed_scales_mixed
Status: current

Rule: `pct<u16>` beside `fixed<i16, frac: 13>` is two scales in one operation (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>, b: fixed<i16, frac: 13>) -> pct<u16> { a + b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:58`.

Fix (`accept/`): bring one to the other with `.to(.., .round, .sat)`.
