### Q26006 filter_direct_form_high_order
Status: current

Rule: direct form above order 2 in fixed point (34.3). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h1: tf<s> = 1 / (1 + s * 10ms);
const h4 = (h1 * h1 * h1 * h1).to(z, .tustin(prewarp: none), ts: 1ms);
shared cmd: A<q15> = 0A;
task smooth(c: shared A<q15>) {
    static y: A<q15> sat filter(h4) realization(.df1) rounding(.trunc) output(.end_of_release) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): hold the order-4 filter in float, where the direct-form rule does not apply: `A<f32>` with no rounding word (34.3 refuses direct form above order 2 in fixed point only).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26006"
slug = "filter_direct_form_high_order"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:11"
message_contains = ["y"]
witness = {}
[accept]
allow = []
```
