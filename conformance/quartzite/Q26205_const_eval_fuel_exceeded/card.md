### Q26205 const_eval_fuel_exceeded
Status: current

Rule: compile-time evaluation exceeded policy.const_eval.fuel steps (15.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
const fn churn() -> u32 {
    var acc: u32 = 0;
    for _ in 0..20_000_000 { acc +%= 1; }
    return acc;
}
const big = churn();
```
Fix (`accept/`): bound the loop below the std fuel of 10_000_000 steps: `0..1_000` (15.1).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q26205"
slug = "const_eval_fuel_exceeded"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:6:13"
message_contains = ["churn", "10_000_000"]
witness = {}
[accept]
allow = []
```
