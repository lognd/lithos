### Q34703 restart_on_non_every_task

Status: current

Rule: `on .fault -> restart` on a task that is not an `every` task (20.1: only an `every` task has a release grid to restart on) (quartzite 20.1, 23.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task console() { }
run console() background on .fault -> restart(max: 3, within: 10s, then: reset_system);
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf console; }
```
Expected: `Q34703 restart_on_non_every_task` at `src/main.qz:2:35`.

Fix (`accept/`): run `console` on an `every` schedule (or drop `on .fault -> restart`).

Test:
```toml
schema = 1
code = "Q34703"
slug = "restart_on_non_every_task"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:35"
message_contains = ["console", "restart"]
witness = {}
[accept]
allow = []
```
