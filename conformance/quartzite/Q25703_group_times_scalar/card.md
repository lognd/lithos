### Q25703 group_times_scalar
Status: current

Rule: group * scalar (incl. rot2 * scalar) (quartzite 14.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn twice(a: rot2<u16>) -> rot2<u16> { a * 2 }
```
Expected: `Q25703 group_times_scalar` at `src/main.qz:1:41`.

Fix (`accept/`): compose the rotation with itself, `a * a`.
