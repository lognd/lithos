### Q26411 lti_roots_inline
Status: current

Rule: .poles() or .zeros() used inline before the root isolator lands (34.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
const h_z = h_s.to(z, .tustin(prewarp: none), ts: 1ms);
require inside_disc: h_z.poles().max_abs() < 0.999;
```
Fix (`accept/`): claim stability with the certificate: `require h_stable: h_z.stable();` (34.6 card, v0).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26411"
slug = "lti_roots_inline"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:22"
message_contains = ["poles"]
witness = {}
[accept]
allow = []
```
