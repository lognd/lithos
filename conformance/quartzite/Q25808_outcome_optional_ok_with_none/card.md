### Q25808 outcome_optional_ok_with_none
Status: current

Rule: two none cases written in one type, `?(?U)` or `?(?U)!E` (15.3; decision N14-M249). Printed nowhere else, with no edit: `?U!E` would drop one of two absences. A nested `(?U)!E` or `?(U!E)` is `Q25830 optional_and_error_nested`; two none cases that nobody wrote are `Q25809 chain_step_none_into_optional_ok` and `Q25810 try_none_into_optional_ok`. Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn lookup(k: u8) -> ?(?u8)!LookupError;
```
Fix (`accept/`): say one of the two absences by a name, or drop it: `-> ?u8!LookupError`.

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
