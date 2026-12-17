### Q25511 pct_width_invalid
Status: current

Rule: `pct<u0>` is refused by name (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn z(x: pct<u0>) -> pct<u0> { x }
```
Expected: `Q25511 pct_width_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): use `pct<u16>`.
