### Q25504 int_to_float_rounding_missing
Status: current

Rule: int.to(f32) without rounding where the interval exceeds the mantissa (quartzite 9.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn widen(x: u32) -> f32 { x.to(f32) }
```
Expected: `Q25504 int_to_float_rounding_missing` at `src/main.qz:1:29`.

Fix (`accept/`): write a rounding word, `.round`.
