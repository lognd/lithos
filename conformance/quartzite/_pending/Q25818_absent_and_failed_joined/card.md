### Q25818 absent_and_failed_joined
Status: current

Pending, grammar gap: quartzite-front reads no optional or outcome type (`?T`, `T!E`), no `error` item, no `try`, `orelse` or `match` expression, no chain and no lambda (a fn is read to its signature of scalar, quantity, array and named types; `crates/quartzite/quartzite-front/src/items/decl.rs`), so Q25818 cannot be checked yet. Kept under `_pending/`, which the lint and the runner skip; move it up once the front end reads these forms. Rule: decision N14-M250 (Release 4 row R4-10).

Rule: `orelse` on a `?T!E` gives one answer to two facts (nothing there, and the lookup failed); one `match` takes the three cases, or `try` passes them on (15.3, 15.5, 23.1). Layer: quartzite stage 2 (THIR, typed). Variant: a chain whose last step is a `?u8!LookupError`.

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn slot(k: u8) -> ?u8;
fn lookup(s: u8) -> ?u8!LookupError;
fn first(k: u8) -> u8 {
    let r = slot(k) !> lookup orelse 0;
    return r;
}
```
Expected: `Q25818 absent_and_failed_joined` at `src/main.qz:5:31` (the `orelse` word; the column is proposed, no check has run); the message says `0` is used when nothing was there and also when the lookup failed, and shows the three-arm `match`.

Fix (`accept/`): one `match` with three arms, or `try` where the function can fail.

Source authored for this case from the examples of decision N14-M250; nothing here has been run.
