### Q25511 pct_width_invalid
Status: current

Rule: a `pct` width that cannot hold 100 percent (or is not an integer width) is refused by name (quartzite 8.1, N14-L491, N14-L492). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn small(x: pct<u5>) -> pct<u5> { x }
```
Expected: `Q25511 pct_width_invalid` at `src/main.qz:1:1`.

Fix (`accept/`): use a width that holds 100 percent, such as `pct<u16>` (100% = 10000 counts).
