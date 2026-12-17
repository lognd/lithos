### Q25512 pct_literal_unitless
Status: current

Rule: a bare number beside or into a `pct` value is refused (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: pct<u16>) -> pct<u16> { (x + 5).to(pct<u16>, .sat) }
```
Expected: `Q25512 pct_literal_unitless` at `src/main.qz:1:33`.

Fix (`accept/`): write the constant with `%` (for example `5%`).
