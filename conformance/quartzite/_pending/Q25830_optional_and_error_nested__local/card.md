### Q25830 optional_and_error_nested
Status: current

Pending, grammar gap: quartzite-front reads no optional or outcome type (`?T`, `T!E`), no `error` item, no `!auto`, no type argument at a call and no chain, `try` or `orelse` expression (a fn is read to its signature of scalar, quantity, array and named types; `crates/quartzite/quartzite-front/src/items/decl.rs`), so Q25830 cannot be checked yet. Kept under `_pending/`, which the lint and the runner skip; move it up once the front end reads these type forms. Rule: decision N14-M249 (Release 4 row R4-09).

Rule: an optional written directly under the error mark, or an outcome written under the optional mark, is a second spelling of the three cases; write `?U!E` (15.3, 23.1). Layer: quartzite stage 2 (THIR, typed). Variant: an annotated local.

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn lookup(k: u8) -> ?u8!LookupError;
fn run(k: u8) {
    let r: (?u8)!LookupError = lookup(k);
}
```
Expected: `Q25830 optional_and_error_nested` at `src/main.qz:4:12`; the message says the nested type is a second way to write the three cases and names `?U!E`. No edit is printed.

Fix (`accept/`): write one flat type: `let r: ?u8!LookupError`.

Source authored for this case from the examples of decision N14-M249; nothing here has been run.
