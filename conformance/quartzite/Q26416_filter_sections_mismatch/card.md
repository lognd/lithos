### Q26416 filter_sections_mismatch
Status: current

Rule: the product of the `sections([..])` elements is not the bound `H` (34.3, decision N14-Q180). Layer: quartzite stage 2. Tustin at 1 ms of `1/(1 + s*10ms)` is `(z + 1)/(21z - 19)`.

Refusing source (`refuse/src/main.qz`):
```quartzite
const h_s: tf<s> = 1 / (1 + s * 10ms);
const h_z = h_s.to(z, .tustin(prewarp: none), ts: 1ms);
shared cmd: A<q15> = 0A;
task smooth(c: shared A<q15>) {
    static y: A<q15> sat filter(h_z) realization(.sos) sections([tf<z, ts: 1ms>(num: [1, 1], den: [21, -18])]) rounding(.trunc) output(.end_of_release) = 0A;
    y = c.read();
}
run smooth(cmd) every 1ms deadline 1ms budget 20us;
```
Fix (`accept/`): write the section whose product is `H`: `den: [21, -19]`.

Source authored for this case from the defining section (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run.

Test:
```toml
schema = 1
code = "Q26416"
slug = "filter_sections_mismatch"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:11"
message_contains = ["y", "sections"]
witness = {}
[accept]
allow = []
```
