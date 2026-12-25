### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `catch` on an absence, a `Latest` (12.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared level: u8 = 0;
task follow(cmd: Latest<u8>) {
    let d = cmd.get() catch return;
    _ = d;
}
run follow(level) every 1ms deadline 1ms budget 10us;
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:3:23` (the word); the message says that `cmd.get()` can be absent, that the word for that is `orelse`, and that `catch` is for a failure.

Fix (`accept/`): write `orelse`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
