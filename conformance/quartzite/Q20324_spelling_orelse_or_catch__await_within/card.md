### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `orelse` on an error, after a wait under a deadline. Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
event done;
task after_done(e: event) {
    (await e within 1ms) orelse return;
}
task finish(e: event) { e.signal(); }
run after_done(done) every 10ms deadline 10ms budget 20us;
run finish(done) every 5ms deadline 5ms budget 5us;
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:3:26` (the word); the message says that `await e within 1ms` can fail, that the word for a failure is `catch`, and that `orelse` is for a value that is absent.

Fix (`accept/`): write `catch`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
