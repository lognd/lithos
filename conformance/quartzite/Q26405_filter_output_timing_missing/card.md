### Q26405 filter_output_timing_missing
Status: current

Rule: filter binding with no output(.end_of_release | .next_release) (34.2, 34.3). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
const h_z = h_s.to(z, .tustin(prewarp: none), ts: 1ms);
shared cmd: A<f32> = 0A;
task smooth(c: shared A<f32>) {
    static y: A<f32> sat filter(h_z) realization(.df2t) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): write `output(.end_of_release)` (34.6 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26405"
slug = "filter_output_timing_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:11"
message_contains = ["y", "output"]
witness = {}
[accept]
allow = []
```
