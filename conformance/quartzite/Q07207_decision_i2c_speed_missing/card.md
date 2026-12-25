### Q07207 decision_i2c_speed_missing
Status: current

Rule: I2C claim without speed: (quartzite 19.1). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let bus = board.i2c1.claim();
```
The claim names no `speed:`. Expected: `Q07207 decision_i2c_speed_missing` at `src/main.qz:1:11`.

Fix (`accept/`): write `speed: 400kHz`. The speed then selects a row of the part's `timingr` table (N14-L471); the
refuse side is run by `qz/tests/pwm_cases.rs` (`the_i2c_cases_refuse_and_accept` covers the later refusals) and
`quartzite-front/tests/i2c.rs` covers this one with its accept side.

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
