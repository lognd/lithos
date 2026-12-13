### Q25807 try_in_no_set_function
Status: current

Rule: try in a function whose signature declares no set (15.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error CfgError = BadHeader | Crc;
fn fetch(b: u8) -> u8!CfgError;
fn read_cfg(b: u8) -> u8 {
    let v = try fetch(b);
    return v;
}
```
Fix (`accept/`): declare a set on the signature: `-> u8!CfgError` (15.5: `-> Cfg!auto or -> Cfg!S`).

Source authored for this case from the defining section and its cards (a `row` card, not a transcribed CARDS.md stanza); nothing here has been run. Open questions: [DEFECTS_gap2.md](../DEFECTS_gap2.md).

Test:
```toml
schema = 1
code = "Q25807"
slug = "try_in_no_set_function"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:4:13"
message_contains = ["read_cfg"]
witness = {}
[accept]
allow = []
```
