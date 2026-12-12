### Q10321 spelling_deleted_policy_entry
Status: current

Rule: policy line naming one of the seven deleted entries (quartzite 2.6, 27.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, timing.overrun: report }
```
Expected: `Q10321 spelling_deleted_policy_entry` at `src/main.qz:1:72`.

Fix (`accept/`): delete the entry; an overrun is always a fault (27.5).
