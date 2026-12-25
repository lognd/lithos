### R25201 dimensionless_literal
Status: current

Rule: a bare literal added to a quantity in a `fn` body (quartzite 7.1, D17, N14-Q296). The kernel owns the code and quartzite prints it (7.2). Ruling D17.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn off(v: V<fixed<i16, frac: 11>>) -> V<fixed<i32, frac: 11>> { v + 1 }
```
Expected: `R25201 dimensionless_literal` at `src/main.qz:1:65`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn off(v: V<fixed<i16, frac: 11>>) -> V<fixed<i32, frac: 11>> { v + 1V }
```
