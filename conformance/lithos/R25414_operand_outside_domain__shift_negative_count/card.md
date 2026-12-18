### R25414 operand_outside_domain

Status: current

Rule: a shift count whose interval contains a negative value (quartzite 3.1).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: u8, n: int<-1..=3>) -> u16 {
    return x << n;
}
```
Expected: `R25414 operand_outside_domain` at `src/main.qz:2:17`.

Fix (`accept/`): narrow the count to `0..=3`.

Test:
```toml
schema = 1
code = "R25414"
slug = "operand_outside_domain"
emitter = "kernel(type_spine)"
stage = 2
[[refuse]]
at = "src/main.qz:2:17"
message_contains = ["<<", "-1..=3"]
witness = {}
[accept]
allow = []
```
