### Q45201 noreturn_fn_returns

Status: current

Rule: a `return` in a user `fn` declared `-> noreturn` (3.0 Declaration) (quartzite 3.0). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn halt() -> noreturn {
    return;
}
```
Expected: `Q45201 noreturn_fn_returns` at `src/main.qz:2:5`.

Fix (`accept/`): end every path in a `noreturn` expression (`loop { }`).

Test:
```toml
schema = 1
code = "Q45201"
slug = "noreturn_fn_returns"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:5"
message_contains = ["halt", "return"]
witness = {}
[accept]
allow = []
```
