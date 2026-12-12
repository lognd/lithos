### Q25215 wrapping_division
Status: current

Rule: division on a wrapping type (quartzite 4.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn half(a: wrapping u16) -> u16 { (a /_ 2).to_int() }
```
Expected: `Q25215 wrapping_division` at `src/main.qz:1:36`.

Fix (`accept/`): convert with `.to_int()` before dividing.
