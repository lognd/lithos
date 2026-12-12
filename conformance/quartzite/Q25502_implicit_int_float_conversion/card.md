### Q25502 implicit_int_float_conversion
Status: current

Rule: implicit int/float conversion (quartzite 9.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn widen(x: u8) -> f32 { x }
```
Expected: `Q25502 implicit_int_float_conversion` at `src/main.qz:1:26`.

Fix (`accept/`): convert with `x.to(f32)` (u8 fits the mantissa, no rounding word).
