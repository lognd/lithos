### Q25505 fixed_scales_mixed
Status: current

Rule: `pct<u8>` (1% a count) beside `pct<u16>` (0.01% a count) is two scales in one operation (quartzite 8.1, N14-L491). Widening is exact through `.to` (times 100), narrowing needs a rounding word. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u8>, b: pct<u16>) -> pct<u16> { a + b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:45`.

Fix (`accept/`): bring one to the other with `.to`.
