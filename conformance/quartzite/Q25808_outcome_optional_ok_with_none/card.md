### Q25808 outcome_optional_ok_with_none
Status: current

Rule: none variant written in an outcome with an optional ok type (15.3). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn lookup(k: u8) -> ?(?u8)!LookupError;
```
Fix (`accept/`): drop the outer none case: `-> (?u8)!LookupError` (15.3: an outcome with a none case has no optional ok type).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25808"
slug = "outcome_optional_ok_with_none"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:21"
message_contains = ["two none cases"]
witness = {}
[accept]
allow = []
```
