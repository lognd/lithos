### Q10334 spelling_waiver_hv_only
Status: current

Rule: hv_only(because:) instead of debug: hv_only assumed(because:) (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
policy { ..std.policy, task.deadline: period, startup.identity: check, waivers: 1 }
fuses { debug: hv_only(because: "reset pin used as GPIO on r2", expires: "2027-06-30") }
```
Expected: `Q10334 spelling_waiver_hv_only` at `src/main.qz:2:16`.

Fix (`accept/`): write `debug: hv_only assumed(..)`.

Note: The accept run may report the acknowledgement as unneeded on esc_a (its reset pin is not a GPIO); 16.1 gives no code for that, so none is allowed.
