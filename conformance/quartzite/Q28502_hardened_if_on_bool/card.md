### Q28502 hardened_if_on_bool
Status: current

Rule: hardened if on a plain bool (26). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn gate(ok: bool) {
    hardened if ok { }
}
```
Fix (`accept/`): take the condition as `hbool`, the wide-distance encoding `hardened if` admits (26).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q28502"
slug = "hardened_if_on_bool"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:5"
message_contains = ["ok"]
witness = {}
[accept]
allow = []
```
