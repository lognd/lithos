### Q17203 policy_loosened_without_waiver
Status: current

Rule: std policy entry set to another value without assumed(because:) (quartzite 27.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, supervision.watchdog: optional }
```
Expected: `Q17203 policy_loosened_without_waiver` at `src/main.qz:1:72`.

Fix (`accept/`): make it a counted clause waiver, `assumed(because: .., expires: ..)`, and allow one waiver (27.7 card).
