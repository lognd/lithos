### Q45301 divisor_may_be_zero

Status: current

Rule: the divisor interval of `.trunc_div` contains zero (quartzite 3.1); `Q45301 divisor_may_be_zero` covers every divisor operand, not only the `/_ /^ /~ /!` family.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn m(a: u8, n: int<0..=9>) -> u8 {
    return a.trunc_div(n);
}
```
Expected: `Q45301 divisor_may_be_zero` at `src/main.qz:2:24`.

Fix (`accept/`): narrow the divisor's interval to exclude zero (`1..=9`).

Test:
```toml
schema = 1
code = "Q45301"
slug = "divisor_may_be_zero"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:24"
message_contains = ["n", "zero"]
witness = {}
[accept]
allow = []
```
