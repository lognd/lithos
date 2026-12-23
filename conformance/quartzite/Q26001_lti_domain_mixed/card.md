### Q26001 lti_domain_mixed
Status: current

Rule: s-domain and z-domain mixed (34.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
const h_z = h_s.to(z, .tustin(prewarp: none), ts: 1ms);
const h_sum = h_z + h_s;
shared cmd: A<f32> = 0A;
task smooth(c: shared A<f32>) {
    static y: A<f32> sat filter(h_sum) realization(.df2t) output(.end_of_release) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): discretize the s-domain operand explicitly: `h_z + h_s.to(z, .zoh, ts: 1ms)` (34.1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26001"
slug = "lti_domain_mixed"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:15"
message_contains = ["s-domain", "z-domain"]
witness = {}
[accept]
allow = []
```
