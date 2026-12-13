### Q26410 dft_sample_interval_missing
Status: current

Rule: dft with no ts: (34.7). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const samples: [mV<i16>; 4] = [0mV, 1mV, 0mV, -1mV];
const spec = dft(samples, window: .hann, norm: .sum);
```
Fix (`accept/`): write the sample interval: `dft(samples, ts: 1ms, window: .hann, norm: .sum)` (B34.19).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26410"
slug = "dft_sample_interval_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:14"
message_contains = ["samples", "ts"]
witness = {}
[accept]
allow = []
```
