### Q25818 absent_and_failed_joined
Status: current

Rule: `orelse` and `catch` on a `?T!E` give one answer to two facts (nothing there, and it failed); one `match` takes the three cases, or `try` passes them on (15.3, 15.5, 23.1, decision N14-M250). Variant: a `?u8` under a deadline is a `?u8!Timeout` (13.1, decision N14-M266). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn slot(k: u8) -> ?u8;
fn first(k: u8) -> u8 {
    return slot(k) within 1ms orelse 0;
}
```
Expected: `Q25818 absent_and_failed_joined` at `src/main.qz:3:31` (the word); the message says that `0` is used when nothing was there and also when the deadline failed, and shows the `match` with its three arms.

Fix (`accept/`): one `match` with three arms.

Source authored for this case from its decision row; both sources parse, no check has run.
