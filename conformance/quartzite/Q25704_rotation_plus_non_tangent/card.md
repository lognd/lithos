### Q25704 rotation_plus_non_tangent
Status: current

Rule: rotation + non-tangent (rot3 + mat) (quartzite 14.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn step(r: rot3<f32, repr: quat>, d: mat<f32, 3, 3>) -> rot3<f32, repr: quat> { r + d }
```
Expected: `Q25704 rotation_plus_non_tangent` at `src/main.qz:1:83`.

Fix (`accept/`): add a tangent (`so3<f32>`), not a matrix.
