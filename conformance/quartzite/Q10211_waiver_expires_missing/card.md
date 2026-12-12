### Q10211 waiver_expires_missing
Status: current

Rule: `expires:` missing on a waiver other than a `relax` (`Q17204 cal_relaxation_unexpired`) or an `unsafe` site (27.4); add `expires: "<yyyy-mm-dd>"` (quartzite 27.4). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1, supervision.watchdog: optional assumed(because: "bench rig, no field use") }
```
Expected: `Q10211 waiver_expires_missing` at `src/main.qz:1:115`.

Fix (`accept/`): add `expires: "2027-06-30"`.
