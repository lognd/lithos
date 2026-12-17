### Q25514 pct_range_invalid
Status: current

Rule: a ranged `pct<u16, lo%..=hi%>` has bounds that are whole 0.01% counts (quartzite 8.1, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn small(x: pct<u16, 0%..=100.005%>) -> pct<u16> { x }
```
Expected: `Q25514 pct_range_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): write the bound on the 0.01% step, such as `100%`.
