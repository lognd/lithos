### Q27211 decision_hyst_trip_tolerance_missing
Status: current

Rule: hyst storing a bounded value without trip_within (10.2). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
task guard(ia: Sensor<auto>) {
    static hi: bool hyst(on: lo > 20A, off: hi < 15A) = false;
    let r = ia.read() orelse return;
    hi.feed(r);
}
run guard(ia) every 1ms deadline 1ms budget 10us;
```
Fix (`accept/`): state the trip tolerance: `trip_within: 5A` (10.3 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
# prelude: pwm
schema = 1
code = "Q27211"
slug = "decision_hyst_trip_tolerance_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:11"
message_contains = ["hi", "trip_within"]
witness = {}
[accept]
allow = []
```
