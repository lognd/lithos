### C53126 block_name_taken
Status: current

Rule: Names (decision N14-L443, N14-M243): in one scope -- the program, or one body -- a name is declared once. A second place that takes it is refused and both places are named. The same name in two bodies is fine.

Refusing source (`refuse/src/main.qz`):
```quartzite
task blink(led: Pin[Output]) { led.set(true); }
task blink(led: Pin[Output]) { led.set(false); }
```
Refused, `C53126 block_name_taken`: `task blink` on line 2 after `task blink` on line 1. The same holds for `let k` twice in one body and a `let` with the name of a parameter.

Fix (`accept/`): give the second task its own name, `task fade`.

Test:
```toml
schema = 1
code = "C53126"
slug = "block_name_taken"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:6"
message_contains = ["blink", "1", "2"]
witness = { name = "blink", scope = "the program" }
[accept]
allow = []
```
