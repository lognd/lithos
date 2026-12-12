### Q10323 spelling_lint_level_warn
Status: current

Rule: lint level `warn` instead of report (quartzite 2.6, 27.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, lint.loop_bound_is_for: warn }
```
Expected: `Q10323 spelling_lint_level_warn` at `src/main.qz:1:96`.

Fix (`accept/`): write `report` (the std level of this lint, so no waiver is needed).
