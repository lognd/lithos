### Q34013 effect_traps_in_no_trap
Status: current

Rule: traps in a no_trap context (15.1, 26). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
no_trap fn narrow(x: u16) -> u8 {
    return x.to(u8, .trap);
}
```
Fix (`accept/`): saturate instead of trapping: `x.to(u8, .sat)`.

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q34013"
slug = "effect_traps_in_no_trap"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:2:12"
message_contains = ["traps"]
witness = {}
[accept]
allow = []
```
