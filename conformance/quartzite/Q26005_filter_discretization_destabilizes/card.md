### Q26005 filter_discretization_destabilizes
Status: current

Rule: discretization moves a stable pole outside the unit circle (34.2). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 200us);
const h_z = h_s.to(z, .forward_euler, ts: 1ms);
shared cmd: A<f32> = 0A;
task smooth(c: shared A<f32>) {
    static y: A<f32> sat filter(h_z) realization(.df2t) output(.end_of_release) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): use a word that keeps the pole inside the unit circle: `.zoh` (34.6 card: forward Euler maps -5000rad/s to z = -4 at 1ms).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26005"
slug = "filter_discretization_destabilizes"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:13"
message_contains = ["forward"]
witness = {}
[accept]
allow = []
```
