### R25503 float_class_crossing
Status: current

Rule: there is no implicit float/float conversion: `f32` to `f64` is written (quartzite 9.1, no implicit int/float or float/float conversion). The accept side states the widening with `.to(f64)`; every `f32` is exactly an `f64`, so no rounding word is needed (the `int.to(f32)` rule: a rounding word only where the interval exceeds the mantissa).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn up(x: f32) -> f64 { x }
```
Expected: `R25503 float_class_crossing` at `src/main.qz:1:24`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn up(x: f32) -> f64 { x.to(f64) }
```
