### Q25806 try_none_not_in_set
Status: current

Rule: try propagates none into a set or signature without it (15.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error CfgError = BadHeader | Crc;
fn lookup(b: u8) -> ?u8;
fn read_cfg(b: u8) -> u8!CfgError {
    let v = try lookup(b);
    return v;
}
```
Fix (`accept/`): add the leading `?` to the signature: `-> ?u8!CfgError` (fix-it of 15.5).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25806"
slug = "try_none_not_in_set"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:4:13"
message_contains = ["none", "read_cfg"]
witness = {}
[accept]
allow = []
```
