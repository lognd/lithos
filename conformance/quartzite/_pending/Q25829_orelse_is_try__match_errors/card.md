### Q25829 orelse_is_try
Status: current

Pending, grammar gap: quartzite-front reads no optional or outcome type (`?T`, `T!E`), no `error` item, no `try`, `orelse` or `match` expression, no chain and no lambda (a fn is read to its signature of scalar, quantity, array and named types; `crates/quartzite/quartzite-front/src/items/decl.rs`), so Q25829 cannot be checked yet. Kept under `_pending/`, which the lint and the runner skip; move it up once the front end reads these forms. Rule: decision N14-M241 (Release 4 row R4-01).

Rule: `e orelse return none` on a `?T` where a none may leave the body (a function whose result has a none case, a task, a lambda without an arrow), and a `match` whose `ok` arm gives the value as it is and whose every other arm hands its case on as it is, is a second spelling of `try`; write `try` (15.5). Layer: quartzite stage 2 (THIR, typed). Variant: rule (b), a `match` that names the member and hands it on.

Refusing source (`refuse/src/main.qz`):
```quartzite
error LookupError = Missing;
fn load(k: u8) -> u8!LookupError;
fn twice(k: u8) -> u8!LookupError {
    let v = match load(k) { ok(q) => q, error.Missing => return error.Missing };
    return v +| v;
}
```
Expected: `Q25829 orelse_is_try` at `src/main.qz:4:13` (the `match` word; the column is proposed, no check has run); the message says the code hands the case on as it is and that is what `try` says.

Fix (`accept/`): write `let v = try load(k);`; an `ok` arm that leaves (`ok(q) => return q`) keeps the `match` legal.

Source authored for this case from the examples of decision N14-M241; nothing here has been run.
