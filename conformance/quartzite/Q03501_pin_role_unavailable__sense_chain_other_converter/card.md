### Q03501 pin_role_unavailable
Status: current

Rule: Q03501 pin_role_unavailable: the `adc` stage of a sense chain fixes converter and channel (N14-Q286); `adc2.ch(3).sense(from: board.i_a, ..)` names a chain that ends at `adc1.ch(1)` (slice 3 wave W5).

Refusing source (`refuse/src/main.qz`):
```quartzite
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us);
let v = adc2.ch(3).sense(from: board.i_a, bandwidth: 5kHz, alias_margin: 20dB);
```
Fix (`accept/`): the claim uses the converter the chain ends at (`from: board.v_bus`).

The board is the `esc_a` fixture; the lines follow the preamble of `examples/bldc_esc/firmware/esc.qz`.

Test:
```toml
schema = 1
code = "Q03501"
slug = "pin_role_unavailable"
emitter = "quartzite"
stage = 0
[[refuse]]
at = "src/main.qz:2:32"
message_contains = ["i_a", "adc1"]
witness = {}
[accept]
allow = []
```
