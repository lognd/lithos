### Q29902 lint_error_absorb
Status: current

Rule: an error set or none absorbed by a default arm (23.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error CfgError = BadHeader | Crc;
fn fetch(b: u8) -> u8!CfgError;
fn read(b: u8) -> u8 {
    return match fetch(b) { ok(v) => v, _ => 0 };
}
```
Fix (`accept/`): name each member instead of `_`: `error.BadHeader => 0, error.Crc => 0` (23.1 (f): the lint names every `_` arm over an error set or none).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q29902"
slug = "lint_error_absorb"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:4:41"
message_contains = []
witness = {}
[accept]
allow = []
```
