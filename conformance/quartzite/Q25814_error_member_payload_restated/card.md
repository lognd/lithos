### Q25814 error_member_payload_restated
Status: current

Rule: error member payload stated differently from the owner module declaration (23.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ParseError = Corrupt | Version(u8);
error LoadError = ParseError | Version(u16);
```
Fix (`accept/`): write the later mention bare: `error LoadError = ParseError | Version;` (23.1: the payload comes from the one declaration).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25814"
slug = "error_member_payload_restated"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:2:32"
message_contains = ["Version"]
witness = {}
[accept]
allow = []
```
