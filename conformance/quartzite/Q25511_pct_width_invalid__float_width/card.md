### Q25511 pct_width_invalid
Status: current

Rule: `pct<f32>` is refused by name (a float or bool is no percent width) (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn z(x: pct<f32>) -> pct<f32> { x }
```
Expected: `Q25511 pct_width_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): use `pct<u16>`.
