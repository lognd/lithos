### Q25512 pct_literal_unitless
Status: current

Rule: a bare number returned as a `pct` value is refused (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f() -> pct<u16> { 50 }
```
Expected: `Q25512 pct_literal_unitless` at `src/main.qz:1:22`.

Fix (`accept/`): write `50%`.
