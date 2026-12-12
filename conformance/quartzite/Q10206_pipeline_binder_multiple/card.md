### Q10206 pipeline_binder_multiple
Status: current

Rule: parse error: more than one $ binder in a stage (quartzite 2.0, 15.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn add(a: f32, b: f32) -> f32 { a + b }
fn mul(a: f32, b: f32) -> f32 { a * b }
fn mix(x: f32, z: f32) -> f32 { x |> add($, z |> mul(2.0, $)) }
```
Expected: `Q10206 pipeline_binder_multiple` at `src/main.qz:3:45`.

Fix (`accept/`): call the inner stage directly, `add($, mul(2.0, z))` (2.1: one `$` binder in scope).
