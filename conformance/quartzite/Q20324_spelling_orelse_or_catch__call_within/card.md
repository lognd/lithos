### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `orelse` on an error, after a call under a deadline, where the call itself cannot fail. Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn level() -> u8;
fn read_level() -> u8 {
    return level() within 2ms orelse 0;
}
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:3:31` (the word); the message says that `level() within 2ms` can fail, that the word for a failure is `catch`, and that `orelse` is for a value that is absent.

Fix (`accept/`): write `catch`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
