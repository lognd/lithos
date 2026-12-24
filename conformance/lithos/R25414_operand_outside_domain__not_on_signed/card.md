### R25414 operand_outside_domain

Status: current

Rule: `~` on an operand that is not a `uN` (quartzite 3.1).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: i8) -> i8 {
    return ~a;
}
```
Expected: `R25414 operand_outside_domain` at `src/main.qz:2:13`.

Fix (`accept/`): take the operand as `u8`.

Test:
```toml
schema = 1
code = "R25414"
slug = "operand_outside_domain"
emitter = "kernel(type_spine)"
stage = 2
[[refuse]]
at = "src/main.qz:2:13"
message_contains = ["~", "-128..=127"]
witness = {}
[accept]
allow = []
```
