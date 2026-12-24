### Q25830 optional_and_error_nested
Status: current

Pending, grammar gap: quartzite-front reads no optional or outcome type (`?T`, `T!E`), no `error` item, no `!auto`, no type argument at a call and no chain, `try` or `orelse` expression (a fn is read to its signature of scalar, quantity, array and named types; `crates/quartzite/quartzite-front/src/items/decl.rs`), so Q25830 cannot be checked yet. Kept under `_pending/`, which the lint and the runner skip; move it up once the front end reads these type forms. Rule: decision N14-M249 (Release 4 row R4-09).

Rule: an optional written directly under the error mark, or an outcome written under the optional mark, is a second spelling of the three cases; write `?U!E` (15.3, 23.1). Layer: quartzite stage 2 (THIR, typed). Variant: a static item type (every place where a type is written).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
static last: (?u8)!LookupError = none;
```
Expected: `Q25830 optional_and_error_nested` at `src/main.qz:2:14`; the message says the nested type is a second way to write the three cases and names `?U!E`. No edit is printed.

Fix (`accept/`): write one flat type: `static last: ?u8!LookupError`.

Source authored for this case from the examples of decision N14-M249; nothing here has been run.
