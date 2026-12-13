### Q26201 require_refuted
Status: current

Rule: require refuted (27.4). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
require dc_high: h_s.dc_gain() > 2;
```
Fix (`accept/`): claim what holds: `h_s.dc_gain() > 0.5` (the DC gain is exactly 1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26201"
slug = "require_refuted"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:1"
message_contains = ["dc_high"]
witness = {}
[accept]
allow = []
```
