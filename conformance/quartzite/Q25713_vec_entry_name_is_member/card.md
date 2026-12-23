### Q25713 vec_entry_name_is_member
Status: current

Rule: vec units entry named like a member of vec (quartzite 40.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
type Arm = vec<f32, 2, units: [len: m, angle: rad]>;
```
Expected: `Q25713 vec_entry_name_is_member` at `src/main.qz:1:32`.

Fix (`accept/`): rename the entry (not a `vec` member name).
