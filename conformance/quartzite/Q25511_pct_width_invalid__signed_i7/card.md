### Q25511 pct_width_invalid
Status: current

Rule: `pct<i7>` cannot hold 100 percent (signed needs i8) (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn z(x: pct<i7>) -> pct<i7> { x }
```
Expected: `Q25511 pct_width_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): use `pct<i16>` once built, or `pct<u16>`.
