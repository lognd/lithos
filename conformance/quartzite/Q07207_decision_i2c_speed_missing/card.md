### Q07207 decision_i2c_speed_missing
Status: current

Rule: I2C take without speed: (quartzite 19.1). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.i2c1.take();
```
The take names no `speed:`. Expected: `Q07207 decision_i2c_speed_missing` at `src/main.qz:1:11`.

Fix (`accept/`): write `speed: 400kHz`. The take then passes the stage-0 check and no `Q07207` is raised. The
build still stops at it: the spec does not say how a bus speed becomes the I2C timing register (19.1 and the
16.1b sequence table are silent), so an I2C take is refused as not built, with that gap named (an open spec
gap, recorded in the decision row; no rule is invented). The run is `qz/tests/pwm_cases.rs`
(`the_i2c_speed_case_refuses_and_accepts`), which accepts the fixed side by its absent `Q07207` and that
message.

The board is the `esc_a` fixture of the Q43015 case; its part facet declares `i2c1`.

Test:
```toml
schema = 1
code = "Q07207"
slug = "decision_i2c_speed_missing"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:1:11"
message_contains = ["i2c1", "speed"]
witness = {}
[accept]
allow = []
```
