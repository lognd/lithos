### Q26415 dft_norm_missing
Status: current

Rule: `dft` or `idft` without `norm:` (write `.sum`, `.unitary`, `.mean` or `.ct_density`) (34.7). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const samples: [mV<i16>; 4] = [0mV, 1mV, 0mV, -1mV];
const spec = dft(samples, ts: 1ms, window: .hann);
```
Fix (`accept/`): write `norm: .mean` (B34.21).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26415"
slug = "dft_norm_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:14"
message_contains = ["norm"]
witness = {}
[accept]
allow = []
```
