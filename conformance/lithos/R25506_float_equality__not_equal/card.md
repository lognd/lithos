### R25506 float_equality
Status: current

Rule: `!=` on a float is the same refusal as `==` (quartzite 9.1: `== !=` on floats is `R25506 float_equality`); `<` is a legal float comparison (10.1).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn same(a: f32, b: f32) -> bool { a != b }
```
Expected: `R25506 float_equality` at `src/main.qz:1:35`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn same(a: f32, b: f32) -> bool { a < b }
```
