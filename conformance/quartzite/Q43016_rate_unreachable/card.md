### Q43016 rate_unreachable
Rule: no representable carrier frequency inside the claim's `at:` interval (5.1a rule 1; fixture timer clock 170 MHz, center counting: 20000.0 Hz and 20004.7 Hz are the neighbours). Layer: quartzite stage 4 (QMIR: resources and claims).

Refusing source (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20000.1Hz..=20000.2Hz, count: .center, break: .outputs_disabled);
```
Fix (`accept/`): `at: 20kHz +/- 0.5%`.

Test:
```toml
schema = 1
code = "Q43016"
slug = "rate_unreachable"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:1:33"
message_contains = ["at", "20000"]
witness = {}
[accept]
allow = []
```
