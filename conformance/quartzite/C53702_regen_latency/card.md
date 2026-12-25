### C53702 regen_latency -- the over-voltage trip behind a filter
Evidence: [A] moteus@49eccf6 (the bus-voltage filter delay let a sharp regeneration pulse exceed the over-voltage limit).

C bug:
```c
vbus_f += 0.02f * (vbus - vbus_f);   /* about 1 ms filter at 20 us */
if (vbus_f > V_OV) brake_on();       /* the filter delays the trip past the bus limit */
```
Naive quartzite (`refuse/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us); sensor vbus: adc adc2.ch(3) from board.v_bus bandwidth 5kHz alias_margin 20dB;   // free-running, as G.1 (one line, so the stanza's `at` keeps its line)
task regen(vbus: Sensor<auto>, brake: Pwm) {
    static vbus_f: V<f32> = 0V;
    let v = vbus.read() orelse return;
    vbus_f = vbus_f + 0.02 * (v - vbus_f);
if vbus_f > 31.2V { brake.duty(100%) commit at tim1.update; }
}
run regen(vbus, brake) every 20us deadline 20us budget 4us;
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;
```
Expected: `C53702 regen_latency`, layer: quartzite proving step as the prover of the H14 `progress` row (cuprite-owned, CANON K4; stage digit cuprite's), at `src/main.qz:11:1`. By 12.7 the accept program's latency is 20 + 20 + 50 (one update per carrier period: `repeat` defaults to 1, 5.1a rule 10) + 31.8 + 1.1 = 122.9 us against the row's 125 us.

Correct quartzite (`accept/src/main.qz`):
```quartzite
let tim1 = board.tim1.claim(at: 20kHz +/- 0.5%, count: .center, break: .outputs_disabled);
let brake = tim1.ch(4).pwm(out: board.g_brl, out_n: board.g_brh, dead_time: 95ns..=105ns);
let adc2 = board.adc2.claim(continuous, min_sample_time: 0.5us); sensor vbus: adc adc2.ch(3) from board.v_bus bandwidth 5kHz alias_margin 20dB;   // free-running, as G.1 (one line, so the stanza's `at` keeps its line)
task regen(vbus: Sensor<auto>, brake: Pwm) {
    let v = vbus.read() orelse return;
if v.hi > 31.2V { brake.duty(100%) commit at tim1.update; } else if v.lo < 30.5V { brake.duty(0%) commit at tim1.update; }   // trip on .hi at the row's `when` level, release on .lo above the 30V supply top (guard rule, cuprite 7.5 H14; 12.7); a filter only for telemetry
}
run regen(vbus, brake) every 20us deadline 20us budget 4us;
progress vbus_clamp: on v_bus within 125us when v_bus > 31.2V;
```
Correct C:
```c
if (vbus > V_OV) brake_on();          /* trip on the raw sample: latency = one ADC period + ISR */
vbus_f += 0.02f * (vbus - vbus_f);    /* filtered value for telemetry only */
```
Why better: the filter state is on the detection path the response-time proof walks, so its delay counts against the 125 us bound. The note `sink_polarity` (cuprite 7.5 guard rule, decision N14-C28) is the same refusal for the accept program with `out:` and `out_n:` exchanged on the brake channel (the main output on the bypass switch).

Test:
```toml
# board: esc_a + cuprite:esc_a.progress.vbus_clamp
schema = 1
code = "C53702"
slug = "regen_latency"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:11:1"
message_contains = ["vbus_clamp", "vbus_f"]
witness = {bound = "125us"}
[accept]
allow = []
```
