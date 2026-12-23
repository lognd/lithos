### Q25709 vec_entry_name_duplicate
Status: current

Rule: name used twice in one vec units list (quartzite 40.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
type PendX = vec<f32, 2, units: [theta: rad, theta: rad/s]>;
```
Expected: `Q25709 vec_entry_name_duplicate` at `src/main.qz:1:46`.

Fix (`accept/`): rename the second entry `omega`.
