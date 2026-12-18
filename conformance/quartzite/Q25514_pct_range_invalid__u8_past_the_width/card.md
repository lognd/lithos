### Q25514 pct_range_invalid
Status: current

Rule: a ranged `pct<u8, lo%..=hi%>` stays inside the width's own interval 0%..=255% (quartzite 8.1, N14-L491, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn small(x: pct<u8, 0%..=256%>) -> pct<u8> { x }
```
Expected: `Q25514 pct_range_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): keep the bounds inside the width.
