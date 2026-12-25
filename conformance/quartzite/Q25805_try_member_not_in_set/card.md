### Q25805 try_member_not_in_set
Status: current

Rule: try propagates a member the declared set lacks (15.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error CfgError = BadHeader | Crc;
error ReadError = CfgError | Timeout;
fn fetch(b: u8) -> u8!ReadError;
fn read_cfg(b: u8) -> u8!CfgError {
    let v = try fetch(b);
    return v;
}
```
Fix (`accept/`): write the propagated member into the declared set: `-> u8!ReadError` (the machine-applicable "add it" fix-it of 15.5). The message also advises to handle the error with `catch` (decision N14-M267).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25805"
slug = "try_member_not_in_set"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:5:13"
message_contains = ["Timeout", "read_cfg", "catch"]
witness = {}
[accept]
allow = []
```
