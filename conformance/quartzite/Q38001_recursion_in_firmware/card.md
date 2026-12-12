### Q38001 recursion_in_firmware

Status: current

Rule: a call cycle in the firmware profile (24.3: no recursion; the systems profile of 37 relaxes it) (quartzite 24.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn walk(x: u8) -> u8 {
    if x == 0 { return 0; }
    return walk(0);
}
```
Expected: `Q38001 recursion_in_firmware` at `src/main.qz:3:12`.

Fix (`accept/`): remove the cycle from the call graph.

Test:
```toml
schema = 1
code = "Q38001"
slug = "recursion_in_firmware"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:3:12"
message_contains = ["walk", "recursion"]
witness = {}
[accept]
allow = []
```
