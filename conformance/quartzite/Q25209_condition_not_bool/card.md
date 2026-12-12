### Q25209 condition_not_bool
Status: current

Rule: condition has type <T>, not bool; compare it (`x != 0`, `.a in f`, `pin.asserted()`) (quartzite 2.0). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn nonzero(x: u8) -> bool { if x { return true; } false }
```
Expected: `Q25209 condition_not_bool` at `src/main.qz:1:32`.

Fix (`accept/`): compare it, `x != 0`.
