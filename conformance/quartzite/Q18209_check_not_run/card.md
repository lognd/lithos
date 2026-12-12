### Q18209 check_not_run
Rule: a required check whose executed count is 0 (27.4). Layer: quartzite stage 1 (build report).

Refusing source (`refuse/src/main.qz`):
```quartzite
suite numerics { b2b: .bitexact, on: [] }
```
Fix (`accept/`): name the observables: `b2b: .bitexact, on: [i_dq, duty_abc]`.

Test:
```toml
schema = 1
code = "Q18209"
slug = "check_not_run"
emitter = "quartzite"
stage = 1
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["b2b", "0"]
witness = {}
[accept]
allow = []
```
