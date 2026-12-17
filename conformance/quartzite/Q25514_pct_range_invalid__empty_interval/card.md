### Q25514 pct_range_invalid
Status: current

Rule: a ranged `pct<u16, lo%..=hi%>` has `lo` not above `hi` (quartzite 8.1, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn small(x: pct<u16, 50%..=10%>) -> pct<u16> { x }
```
Expected: `Q25514 pct_range_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): write the low bound first.
