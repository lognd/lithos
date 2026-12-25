### Q20324 spelling_orelse_or_catch
Status: current

Rule: `orelse` handles an absence (`?T`), `catch` handles an error (`T!E`); the wrong one of the two is refused (15.5, decision N14-M266). Variant: `catch` on an absence, after a chain that can only be absent. Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn slot(k: u8) -> ?u8;
fn scale(v: u8) -> u8;
fn first(k: u8) -> u8 {
    return k !> slot |> scale catch 0;
}
```
Expected: `Q20324 spelling_orelse_or_catch` at `src/main.qz:4:31` (the word); the message says that `k !> slot |> scale` can be absent, that the word for that is `orelse`, and that `catch` is for a failure.

Fix (`accept/`): write `orelse`; the edit is machine-applicable.

Source authored for this case from its decision row; both sources parse, no check has run.
