### Q45202 noreturn_fn_path_completes

Status: current

Rule: a user `fn` declared `-> noreturn` with a path that reaches the end of its body (3.0 Declaration) (quartzite 3.0). Layer: quartzite stage 4 (QMIR: resources, claims, dataflow).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn halt() -> noreturn {
}
```
Expected: `Q45202 noreturn_fn_path_completes` at `src/main.qz:1:4`.

Fix (`accept/`): end the path in a `noreturn` expression (`loop { }`).

Test:
```toml
schema = 1
code = "Q45202"
slug = "noreturn_fn_path_completes"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:1:4"
message_contains = ["halt"]
witness = {}
[accept]
allow = []
```
