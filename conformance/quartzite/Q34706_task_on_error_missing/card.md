### Q34706 task_on_error_missing

Status: current

Rule: a task body whose `try` can propagate an error to its run line, and a run line with no `on_error` (20.5 card) (quartzite 20.1, 20.5). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task monitor(batt: Sensor<auto>) {
    let r = try batt.read();
    alive;
}
run monitor(batt) every 1s deadline 1s budget 3ms alive_on_error .yes;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf monitor; }
```
Expected: `Q34706 task_on_error_missing` at `src/main.qz:5:1`.

Fix (`accept/`): write `on_error count(batt_errs, max: 5 consecutive, then: reset_system)` on the run line (with `shared batt_errs: u16 sat = 0;`).

`batt` is a prelude sensor (DEFECTS.md item 1). `alive_on_error .yes` is written in both workspaces so that only the missing `on_error` differs (`Q37208 decision_alive_on_error_missing` is its own case).

Test:
```toml
schema = 1
code = "Q34706"
slug = "task_on_error_missing"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:5:1"
message_contains = ["monitor", "on_error"]
witness = {}
[accept]
allow = []
```
