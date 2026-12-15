### Q43001 resource_taken_twice

Status: current

Rule: one resource is taken twice (quartzite 5.1a). Layer: quartzite stage 4.

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let again = board.tim1.take(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
```
Expected: `Q43001 resource_taken_twice` at `src/main.qz:2:13`.

Fix (`accept/`): use the first handle; delete the second take.

The board is the `esc_a` fixture of the Q43015 case. The other forms of the card (lend, linear handles) have no case here.

Test:
```toml
schema = 1
code = "Q43001"
slug = "resource_taken_twice"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:2:13"
message_contains = ["tim1", "taken twice"]
witness = {}
[accept]
allow = []
```
