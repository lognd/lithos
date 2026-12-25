### R25101 intermediate_over_64
Status: current

Rule: a result needing more than 64 bits is refused; the named wide primitives (`mul_div`, `.sum()`, `.div(.., to:)`, `fma`) choose their intermediate width from the operand intervals and are exempt (quartzite 3.1).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i32, frac: 0>) -> fixed<i32, frac: 0> { return ((a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a) + (a * a)).to(fixed<i32, frac: 0>, .round); }
```
Expected: `R25101 intermediate_over_64` at `src/main.qz:1:63`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn f(a: fixed<i32, frac: 0>) -> fixed<i32, frac: 0> { return a.mul_div(a, 1, .round); }
```
