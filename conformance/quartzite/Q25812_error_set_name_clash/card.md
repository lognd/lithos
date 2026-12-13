### Q25812 error_set_name_clash
Status: current

Rule: error-set name clashes with a member or another set (23.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error CfgError = BadHeader | Crc;
error CfgError = Timeout;
```
Fix (`accept/`): rename the second set: `error LinkError = Timeout;` (23.1: set and member names share one namespace).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25812"
slug = "error_set_name_clash"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:7"
message_contains = ["CfgError"]
witness = {}
[accept]
allow = []
```
