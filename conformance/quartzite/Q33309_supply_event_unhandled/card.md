### Q33309 supply_event_unhandled
Rule: the board exports the `supply_event` `brownout` (`SupplyEvent@1`) and the program has no `fuses { bod: }` level (12.7). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
mode boot entry { on .arm -> drive; }
mode drive { on .disarm -> boot; }
mode safe_m safe { }
```
Fix (`accept/`): add `fuses { bod: 2.8V }` (an option-byte reset level of the part, 16.1).

Test:
```toml
# board: esc_a whose `vin` takes `supply_event` from a user-supplied pack with one row, `brownout` (cuprite 7.4)
schema = 1
code = "Q33309"
slug = "supply_event_unhandled"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["brownout"]
witness = {}
[accept]
allow = []
```
