### Q10332 spelling_waiver_dc
Status: current

Rule: dc(because:) instead of bandwidth dc assumed(because:) (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1 }
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us);
let vbus = adc2.ch(3).sense(from: board.v_bus, bandwidth: .dc assumed(because: "the bus moves over seconds", expires: "2027-06-30"));
```
Expected: `Q10332 spelling_waiver_dc` at `src/main.qz:3:46`.

Fix (`accept/`): write the clause waiver `bandwidth dc assumed(..)`.
