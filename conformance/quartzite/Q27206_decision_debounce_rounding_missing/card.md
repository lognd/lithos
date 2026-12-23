### Q27206 decision_debounce_rounding_missing
Status: current

Rule: debounce duration not a whole number of store periods and no rounding written (10.2). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared btn: bool = false;
task scan(b_in: shared bool) {
    static b: bool debounce(20ms) = false;
    b = b_in.read();
}
run scan(btn) every 6ms deadline 6ms budget 5us;
```
Fix (`accept/`): write the rounding: `debounce(20ms, .ceil)` (10.3 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q27206"
slug = "decision_debounce_rounding_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:11"
message_contains = ["20ms", "6ms"]
witness = {}
[accept]
allow = []
```
