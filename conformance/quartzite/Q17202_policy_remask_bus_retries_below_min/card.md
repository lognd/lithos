### Q17202 policy_remask_bus_retries_below_min
Status: current

Rule: input.remask_bus_retries below 2 (quartzite 22.3, 27.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, input.remask_bus_retries: 1 }
```
Expected: `Q17202 policy_remask_bus_retries_below_min` at `src/main.qz:1:72`.

Fix (`accept/`): write at least 2.
