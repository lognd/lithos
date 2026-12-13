### Q25815 outcome_op_on_non_outcome
Status: current

Rule: try, orelse or outcome match applied to a value with no outcome type (15.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(x: u8) -> u8 {
    return x orelse 0;
}
```
Fix (`accept/`): delete the `orelse` (15.5 fix-it: x is not an outcome, orelse has nothing to handle).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25815"
slug = "outcome_op_on_non_outcome"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:12"
message_contains = ["not an outcome"]
witness = {}
[accept]
allow = []
```
