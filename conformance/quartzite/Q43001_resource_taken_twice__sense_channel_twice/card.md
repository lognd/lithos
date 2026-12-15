### Q43001 resource_taken_twice
Status: current

Rule: Q43001 resource_taken_twice: one converter channel is read by two `sense` takes (5.1a rule 8, slice 3 wave W5).

Refusing source (`refuse/src/main.qz`):
```quartzite
let adc2 = board.adc2.take(continuous, sample_time: 0.5us);
let v = adc2.ch(3).sense(from: board.v_bus, bandwidth: 5kHz, alias_margin: 20dB);
let w = adc2.ch(3).sense(from: board.v_bus, bandwidth: 5kHz, alias_margin: 20dB);
```
Fix (`accept/`): one `sense` of the channel; share its handle.

The board is the `esc_a` fixture; the lines follow the preamble of `examples/bldc_esc/firmware/esc.qz`.

Test:
```toml
schema = 1
code = "Q43001"
slug = "resource_taken_twice"
emitter = "quartzite"
stage = 4
[[refuse]]
at = "src/main.qz:3:9"
message_contains = ["adc2.ch(3)", "taken twice"]
witness = {}
[accept]
allow = []
```
