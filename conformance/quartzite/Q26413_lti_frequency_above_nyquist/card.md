### Q26413 lti_frequency_above_nyquist
Status: current

Rule: z-domain response read at a frequency outside 0Hz..=fs/2 (34.7). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
const h_z = h_s.to(z, .tustin(prewarp: none), ts: 1ms);
require alias_reject: h_z.mag_at(1.2kHz) <= -10dB;
```
Fix (`accept/`): read the response at the aliased frequency inside 0Hz..=500Hz: `h_z.mag_at(200Hz)` (B34.18).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26413"
slug = "lti_frequency_above_nyquist"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:23"
message_contains = ["1.2kHz", "500Hz"]
witness = {}
[accept]
allow = []
```
