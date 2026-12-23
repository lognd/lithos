### Q26203 const_fn_error
Status: current

Rule: const fn error at compile time (27.4). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_hp: tf<s> = s * 10ms / (1 + s * 10ms);
const h_z = h_hp.to(z, .matched(dc_correct: yes), ts: 1ms);
shared cmd: A<f32> = 0A;
task smooth(c: shared A<f32>) {
    static y: A<f32> sat filter(h_z) realization(.df2t) output(.end_of_release) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): `dc_correct: no` (34.2: `.matched(dc_correct: yes)` is refused with `Q26203 const_fn_error` when H_s(0) is 0, as for this high-pass).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26203"
slug = "const_fn_error"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:13"
message_contains = ["dc_correct"]
witness = {}
[accept]
allow = []
```
