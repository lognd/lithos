### Q37208 decision_alive_on_error_missing

Status: current

Rule: a supervision leaf whose run line has `on_error` and no `alive_on_error` (B20.11) (quartzite 20.1, 21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared errs: u16 sat = 0;
task monitor(batt: Sensor<auto>) {
    let r = try batt.read();
    alive;
}
run monitor(batt) every 1s deadline 1s budget 3ms on .error -> count(errs, consecutive: 5, then: reset_system);
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf monitor; }
```
Expected: `Q37208 decision_alive_on_error_missing` at `src/main.qz:6:1`.

Fix (`accept/`): write `alive: true` (or `false`) in the run line's `count` action.

`batt` is a prelude sensor (DEFECTS.md item 1). The leaf names no `within`, so its alive bound is derived (21.4).

Test:
```toml
schema = 1
code = "Q37208"
slug = "decision_alive_on_error_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:6:1"
message_contains = ["monitor", "alive_on_error"]
witness = {}
[accept]
allow = []
```
