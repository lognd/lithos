### Q27202 decision_compound_assign_mode_missing
Status: current

Rule: x += e on a binding with no store mode while policy.int.compound_assign is unset (3.1, 27.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
task tally() {
    var class3: u8 = 0;
    class3 += 1;
}
run tally() every 10ms deadline 10ms budget 5us;
```
Fix (`accept/`): write the mode at the operator: `class3 +|= 1;` (3.2 card).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q27202"
slug = "decision_compound_assign_mode_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["class3", "compound_assign"]
witness = {}
[accept]
allow = []
```
