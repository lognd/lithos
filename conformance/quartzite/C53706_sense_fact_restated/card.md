### C53706 sense_fact_restated
Rule: a sensor bound `from board.<chain>` that authors a field the cuprite `sense_chain` carry exports (6). Layer: quartzite stage 0 (fact DB: reader check at the sensor binding, CANON K3; stage digit cuprite's).

Refusing source (`refuse/src/main.qz`):
```quartzite
let vbus = board.adc2.ch(3).sense(from: board.v_bus, range: 0V..=60V, bandwidth: 5kHz, alias_margin: 20dB);
task mon(vbus: Sensor<auto>) { let v = vbus.read() orelse return; }
run mon(vbus) every 20us deadline 20us budget 4us;
```
Fix (`accept/`): delete `range 0V..=60V`; the range is read from the chain.

Test:
```toml
schema = 1
code = "C53706"
slug = "sense_fact_restated"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:1:52"
message_contains = ["range", "v_bus"]
witness = {}
[accept]
allow = []
```
