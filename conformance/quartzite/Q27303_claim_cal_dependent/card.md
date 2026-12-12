### Q27303 claim_cal_dependent
Rule: a claim that holds for only part of a calibration field's declared interval (25.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
calibration motor_cal at flash.cal_page version 1 compat backward checksum crc32 switch page_flip on_invalid safe_hold { ki: f32 in 0..=200 from external("tuning") }
require i_bound: norm(i_dq) <= 30A observe [i_dq];      // refuted for ki above 150 in the fixture plant
mode normal entry { }
mode safe_hold safe { }
```
Fix (`accept/`): narrow the field to `ki: f32 in 0..=150 from external("tuning")`.

Test:
```toml
schema = 1
code = "Q27303"
slug = "claim_cal_dependent"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["i_bound", "ki"]
witness = {}
[accept]
allow = []
```
