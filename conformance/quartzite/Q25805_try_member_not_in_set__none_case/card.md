### Q25805 try_member_not_in_set
Status: current

Rule: `try` propagates a member that the declared set lacks (15.5). The message advises to add the member, or to handle it with a `match`, because the operand has a none case and `catch` is `Q25818 absent_and_failed_joined` there (decision N14-M267). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error CfgError = BadHeader | Crc;
error ReadError = CfgError | Timeout;
fn fetch(b: u8) -> ?u8!ReadError;
fn read_cfg(b: u8) -> ?u8!CfgError {
    let v = try fetch(b);
    return v;
}
```
Expected: `Q25805 try_member_not_in_set` at `src/main.qz:5:13`.

Fix (`accept/`): write the propagated member into the declared set: `-> ?u8!ReadError`.

Source authored for this case from its decision row; both sources parse, no check has run.
