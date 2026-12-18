### Q25514 pct_range_invalid
Status: current

Rule: a ranged `pct<u8, lo%..=hi%>` has bounds on its own step, whole percent (one count of `pct<u8>` is 1%, `100% = 100`), inside 0%..=255% (quartzite 8.1, N14-L491, N14-L498). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn small(x: pct<u8, 0.5%..=100%>) -> pct<u8> { x }
```
Expected: `Q25514 pct_range_invalid` at `src/main.qz:1:1`, naming the 1% count.

Fix (`accept/`): write the bounds in whole percent.
