### Q26404 filter_sections_missing
Status: current

Rule: sos realization with neither sections([..]) nor sections(derived) (34.3). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
const h_z = h_s.to(z, .tustin(prewarp: none), ts: 1ms);
shared cmd: A<q15> = 0A;
task smooth(c: shared A<q15>) {
    static y: A<q15> sat filter(h_z) realization(.sos) rounding(.trunc) output(.end_of_release) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): for this first-order filter, `realization(.df1)` (the 34.6 card fix `sections([..])` needs pole and zero values the spec does not show how to write, and `sections(derived)` is v0.5; DEFECTS_gap2.md).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26404"
slug = "filter_sections_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:11"
message_contains = ["y", "sections"]
witness = {}
[accept]
allow = []
```
