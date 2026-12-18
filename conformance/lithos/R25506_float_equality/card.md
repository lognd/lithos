### R25506 float_equality
Status: current

Rule: `==` on a float is refused: a float equality is a tolerance or a bit test, never `==` (quartzite 9.1, 10.1; card B9.1).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn same(a: f32, b: f32) -> bool { a == b }
```
Expected: `R25506 float_equality` at `src/main.qz:1:35`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn same(a: f32, b: f32) -> bool { a in b +/- 1ulp }
```
