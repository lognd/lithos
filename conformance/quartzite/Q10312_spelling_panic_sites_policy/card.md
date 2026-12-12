### Q10312 spelling_panic_sites_policy
Status: current

Rule: policy release.panic_sites (quartzite 2.6, 27.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, release.panic_sites: 0 }
```
Expected: `Q10312 spelling_panic_sites_policy` at `src/main.qz:1:72`.

Fix (`accept/`): delete the policy key; the limit is `budget { panic_sites: 0 }` under the release variant (the fix-it writes it there).
