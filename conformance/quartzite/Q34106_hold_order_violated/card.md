### Q34106 hold_order_violated
Status: current

Rule: holds nested out of declaration order (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared a: u8 = 0;
shared b: u8 = 0;
task both(pa: shared u8, pb: shared u8) {
    hold pb within 2ms { hold pa within 1ms { pa = pb; } }
}
run both(a, b) every 10ms deadline 10ms budget 10us;
```
Fix (`accept/`): nest in declaration order: `hold pa .. { hold pb .. { } }` (`a` is declared before `b`).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34106"
slug = "hold_order_violated"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:4:26"
message_contains = ["a", "b"]
witness = {}
[accept]
allow = []
```
