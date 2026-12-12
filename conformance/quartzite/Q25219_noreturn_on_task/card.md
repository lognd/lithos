### Q25219 noreturn_on_task
Status: current

Rule: noreturn on a task, which has no return type (quartzite 3.0). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
task spin() -> noreturn { loop { } }
run spin() every 10ms budget 5us;
```
Expected: `Q25219 noreturn_on_task` at `src/main.qz:1:16`.

Fix (`accept/`): a task has no return type: drop `-> noreturn`.
