### Q25803 chain_plain_mark_adds_member
Status: current

Rule: |> step that adds a member (head or mid-chain) (quartzite 15.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ReadError = Timeout;
fn read(raw: u8) -> u8!Timeout { if raw == 0 { return error.Timeout; } raw }
fn get(raw: u8) -> u8 { raw |> read orelse 0 }
```
Expected: `Q25803 chain_plain_mark_adds_member` at `src/main.qz:3:29`.

Fix (`accept/`): mark the fallible step `!>`.
