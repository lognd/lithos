### Q25511 pct_width_invalid
Status: current

Rule: `pct<u7>` is refused by name: `u7` is no standard integer width, so it is `Q25511`, not `Q25517` (quartzite 8.1, N14-L491, N14-L660). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn z(x: pct<u7>) -> pct<u7> { x }
```
Expected: `Q25511 pct_width_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): use `pct<u8>`.
