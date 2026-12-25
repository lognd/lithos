### Q25818 absent_and_failed_joined
Status: current

Rule: `orelse` and `catch` on a `?T!E` give one answer to two facts (nothing there, and it failed); one `match` takes the three cases, or `try` passes them on (15.3, 15.5, 23.1, decision N14-M250). Variant: a call that returns `?u8!LookupError`. Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn slot(k: u8) -> ?u8;
fn lookup(s: u8) -> ?u8!LookupError;
fn first(k: u8) -> u8 {
    return lookup(k) orelse 0;
}
```
Expected: `Q25818 absent_and_failed_joined` at `src/main.qz:5:22` (the word); the message says that `0` is used when nothing was there and also when the lookup failed, and shows the `match` with its three arms.

Fix (`accept/`): one `match` with three arms, or `try` where the function can fail.

Source authored for this case from its decision row; both sources parse, no check has run.
