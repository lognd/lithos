### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `orelse` on an error, a sensor reading (12.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
task watch(ia: Sensor<auto>) {
    let v = ia.read() orelse return;
    _ = v;
}
run watch(ia) every 1ms deadline 1ms budget 10us;
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:2:23` (the word); the message says that `ia.read()` can fail, that the word for a failure is `catch`, and that `orelse` is for a value that is absent.

Fix (`accept/`): write `catch`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
