### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `orelse` on an error, after a chain that can fail. Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error BusError = Nack;
fn rd(k: u8) -> u8!BusError;
fn scale(v: u8) -> u8;
fn first(k: u8) -> u8 {
    return k !> rd |> scale orelse 0;
}
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:5:29` (the word); the message says that `k !> rd |> scale` can fail, that the word for a failure is `catch`, and that `orelse` is for a value that is absent.

Fix (`accept/`): write `catch`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
