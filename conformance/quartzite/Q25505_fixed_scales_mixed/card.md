### Q25505 fixed_scales_mixed
Status: current

Rule: mixed runtime fixed scales in one operation (quartzite 8.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn add(a: fixed<i16, 11>, b: fixed<i16, 15>) -> fixed<i32, 15> { a + b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:68`.

Fix (`accept/`): bring both to one scale with `.to(..)` (finer scale is exact).
