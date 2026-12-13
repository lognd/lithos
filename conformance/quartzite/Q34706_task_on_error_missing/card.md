### Q34706 task_on_error_missing

Status: current

Rule: a task body whose `try` can propagate an error to its run line, and a run line with no `on .error` reaction (20.5 card) (quartzite 20.1, 20.5). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task monitor(batt: Sensor<auto>) {
    let r = try batt.read();
    alive;
}
run monitor(batt) every 1s deadline 1s budget 3ms;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf monitor; }
```
Expected: `Q34706 task_on_error_missing` at `src/main.qz:5:1`.

Fix (`accept/`): write `on .error -> count(batt_errs, consecutive: 5, then: reset_system, alive: true)` on the run line (with `shared batt_errs: u16 sat = 0;`).

`batt` is a prelude sensor (DEFECTS.md item 1). The fix writes `alive: true` in the `count` action so that it does not raise `Q37208 decision_alive_on_error_missing` (its own case); the refusing run line has no action, so it carries no `alive:` (N14-Q189).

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
