# A11. `G70201 rig_logic_in_release`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A11. `G70201 rig_logic_in_release``.

- Bug class: A plant model or emulator reaching a release bitstream.
- Evidence: (no mined commit; rule from 6.9, Build profiles, and CANON K26).
- Naive galena (`refuse/src/main.gln`):
```galena
module top(bus: esc_f_bus.Axil, hb: bool at async(hb) { role: .heartbeat }, enc_a: bool at async(enc_a), enc_b: bool at async(enc_b), adc_miso: bool at async(adc_miso)) on sys {   // profile release (the default)
    inst ctl   = foc_current(bus: bus, hb: hb, enc_a: enc_a, enc_b: enc_b, adc_miso: adc_miso);
    inst plant = pmsm_plant(gates: ctl.gates, brake: ctl.brake);   // rig plant in a release module
}
```
- Expected: `G70201 rig_logic_in_release`, layer galena stage 7 (build profiles), emitter `galena`, at `src/main.gln:3:18`.
- Correct galena (`accept/src/main.gln`):
```galena
profile test_rig { module rig_top(bus: esc_f_bus.Axil, hb: bool at async(hb) { role: .heartbeat }, enc_a: bool at async(enc_a), enc_b: bool at async(enc_b), adc_miso: bool at async(adc_miso)) on sys { inst ctl = foc_current(bus: bus, hb: hb, enc_a: enc_a, enc_b: enc_b, adc_miso: adc_miso); inst plant = pmsm_plant(gates: ctl.gates, brake: ctl.brake); } }
```
- Why better: A release image hash that contains rig logic would ship a simulated plant inside a real drive; the profile is a manifest field, so the refusal is mechanical.
