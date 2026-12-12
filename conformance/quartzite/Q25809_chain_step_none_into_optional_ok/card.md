### Q25809 chain_step_none_into_optional_ok
Status: current

Rule: none variant produced by a chain step into an optional ok (15.3). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn slot(k: u8) -> ?u8;
fn lookup(s: u8) -> (?u8)!LookupError;
fn find(k: u8) -> u8 {
    let r = slot(k) !> lookup orelse 0;
    return r;
}
```
Fix (`accept/`): write the stage as `u8 -> ?u8!LookupError` so the step union has one none case (15.3).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25809"
slug = "chain_step_none_into_optional_ok"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:13"
message_contains = ["lookup"]
witness = {}
[accept]
allow = []
```
