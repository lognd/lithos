### Q26503 aw_kind_reserved
Rule: the anti-windup kind `conditional` (reserved, CANON K28) (34.0). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const cfg_c: PidCfg<A, V> = PidCfg(kp: 0.8[V/A], ki: 120[V/(A*s)], kd: 0[V*s/A], d_filter: .identity, aw: conditional, limits: -12V..=12V);
```
Fix (`accept/`): `aw: back_calc(2Hz)` or `aw: clamp`.

Test:
```toml
schema = 1
code = "Q26503"
slug = "aw_kind_reserved"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:1:107"
message_contains = ["conditional"]
witness = {}
[accept]
allow = []
```
