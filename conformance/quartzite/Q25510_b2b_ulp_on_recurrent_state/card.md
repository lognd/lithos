### Q25510 b2b_ulp_on_recurrent_state
Rule: `b2b within n ulp` on a recurrent f32 observable (CANON K19) (28.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
task att() { static q_ref: rot3<f32, repr: quat> = .identity; }
suite numerics { b2b within 4 ulp on [att.q_ref] }
```
Fix (`accept/`): `b2b within(a6) on [att.q_ref]` with an authored `a6` band (28.1).

Test:
```toml
schema = 1
code = "Q25510"
slug = "b2b_ulp_on_recurrent_state"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:39"
message_contains = ["q_ref", "recurrent"]
witness = {}
[accept]
allow = []
```
