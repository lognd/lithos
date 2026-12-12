### Q34710 on_error_count_store_mode_missing

Status: current

Rule: the counter of `on_error count(c, ..)` declared with no store mode (B20.15) (quartzite 20.1, 20.5). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared errs: u16 = 0;
task monitor(batt: Sensor<auto>) {
    let r = try batt.read();
    alive;
}
run monitor(batt) every 1s deadline 1s budget 3ms on_error count(errs, max: 5 consecutive, then: reset_system) alive_on_error .yes;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf monitor; }
```
Expected: `Q34710 on_error_count_store_mode_missing` at `src/main.qz:1:8`.

Fix (`accept/`): declare the counter `sat`: `shared errs: u16 sat = 0;`.

`batt` is a prelude sensor (DEFECTS.md item 1).

Test:
```toml
schema = 1
code = "Q34710"
slug = "on_error_count_store_mode_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:1:8"
message_contains = ["errs", "sat"]
witness = {}
[accept]
allow = []
```
