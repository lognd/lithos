### Q25706 shape_broadcast
Status: current

Rule: broadcasting (quartzite 14.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn shift(v: vec<f32, 3>) -> vec<f32, 3> { v + 1.0 }
```
Expected: `Q25706 shape_broadcast` at `src/main.qz:1:45`.

Fix (`accept/`): add a `vec` of the same shape.
