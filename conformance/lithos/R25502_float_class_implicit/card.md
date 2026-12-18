### R25502 float_class_implicit
Status: current

Rule: an `ieee f32` carries every value class (inf, nan); it enters `f32` (finite) only through `.to(f32, .check)` or a refining `match` (quartzite 9.1 value classes, trust boundary; card B9.3).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn keep(raw: ieee f32) -> f32 { raw }
```
Expected: `R25502 float_class_implicit` at `src/main.qz:1:33`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn keep(raw: ieee f32) -> f32 { match raw { .finite(v) => v, .inf(s) => 0.0, .nan => 0.0 } }
```
