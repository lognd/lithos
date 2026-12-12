### Q10207 waiver_because_missing
Status: current

Rule: parse error: because: missing or empty on a waiver other than an `unsafe` site (27.4) (quartzite 2.0, 27). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1, supervision.watchdog: optional assumed(because: "", expires: "2027-06-30") }
```
Expected: `Q10207 waiver_because_missing` at `src/main.qz:1:123`.

Fix (`accept/`): write the reason, `because: "bench rig, no field use"` (27.7 card).
