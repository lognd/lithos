### Q34713 storm_stamp_unavailable
Rule: an external-edge `source` with `on_storm` whose arrival check has no stamp: the tick that advances the 64-bit count is not `periodic`, or its row is not above the vector's (21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
source ir_edge: event(board.exti5) rate ..=115kHz on .storm -> mask_for(1ms);
fn on_ir() inside interrupt { }
ir_edge -> on_ir() budget 2us;
```
Fix (`accept/`): write `rate ..=9.6kHz` on the `source` line (at 115 kHz the vector's deadline, 8.696 us, is not longer than the prelude tick's 10 us period; at 9.6 kHz it is 104.2 us and the vector sits below the tick). The accept case is a 9.6 kHz sender: a line that really runs at 115 kHz keeps its `max_rate` and raises the tick above it, or writes `every >= d` on the arrow (21.3).

Test:
```toml
schema = 1
code = "Q34713"
slug = "storm_stamp_unavailable"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["ir_edge", "tick"]
witness = {}
[accept]
allow = []
```
