### Q17204 cal_relaxation_unexpired -- the current limit switched off for calibration
Evidence: [A] ODrive@a6587f8 (overcurrent during motor calibration; the fix ignored the current limit during calibration).

C bug:
```c
if (state != CALIBRATING && i > I_LIM) fault();   /* "for now we just ignore the current limit during calibration" */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
mode boot entry { on .cal -> cal; on .arm -> drive; }
mode cal {
    relax i_bound: norm(i_dq) <= 45A assumed(cal_relaxation, because: "alignment overshoot", expires: "2027-06-30");
    on .cal_done -> boot;
}
mode drive { on .disarm -> boot; }
require i_bound: norm(i_dq) <= 30A observe [i_dq];
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1 }
```
Expected: `Q17204 cal_relaxation_unexpired`, layer: quartzite stage 1 (CST/AST: policy and waiver forms), at `src/main.qz:3:94`.

Correct quartzite (`accept/src/main.qz`):
```quartzite
mode boot entry { on .cal -> cal; on .arm -> drive; }
mode cal {
    relax i_bound: norm(i_dq) <= 45A assumed(cal_relaxation, because: "alignment overshoot", expires: on mode_exit);
    on .cal_done -> boot;
}
mode drive { on .disarm -> boot; }
require i_bound: norm(i_dq) <= 30A observe [i_dq];
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1 }
```
Correct C:
```c
float lim = (state == CALIBRATING) ? I_LIM_CAL : I_LIM;   /* restored on every exit path, faults included */
if (i > lim) fault();
```
Why better: the relaxation is a counted waiver bounded by the mode, so it is visible in the build report and cannot outlive calibration.

Test:
```toml
schema = 1
code = "Q17204"
slug = "cal_relaxation_unexpired"
emitter = "quartzite"
stage = 1
[[refuse]]
at = "src/main.qz:3:94"
message_contains = ["i_bound", "on mode_exit"]
witness = {}
[accept]
allow = []
```
