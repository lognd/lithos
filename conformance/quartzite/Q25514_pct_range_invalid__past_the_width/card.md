### Q25514 pct_range_invalid
Status: current

Rule: a ranged `pct<u16, lo%..=hi%>` stays inside the width's own interval 0%..=655.35% (quartzite 8.1, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn small(x: pct<u16, 0%..=700%>) -> pct<u16> { x }
```
Expected: `Q25514 pct_range_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): keep the bounds inside the width.
