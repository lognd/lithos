### Q25829 orelse_is_try
Status: current

Pending, grammar gap: quartzite-front reads no optional or outcome type (`?T`, `T!E`), no `error` item, no `try`, `orelse` or `match` expression, no chain and no lambda (a fn is read to its signature of scalar, quantity, array and named types; `crates/quartzite/quartzite-front/src/items/decl.rs`), so Q25829 cannot be checked yet. Kept under `_pending/`, which the lint and the runner skip; move it up once the front end reads these forms. Rule: decision N14-M241 (Release 4 row R4-01).

Rule: `e orelse return none` on a `?T` where a none may leave the body (a function whose result has a none case, a task, a lambda without an arrow), and a `match` whose `ok` arm gives the value as it is and whose every other arm hands its case on as it is, is a second spelling of `try`; write `try` (15.5). Layer: quartzite stage 2 (THIR, typed). Variant: a return type with a none case.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn slot(k: u8) -> ?u8;
fn next(k: u8) -> ?u8 {
    let v = slot(k) orelse return none;
    return v +| 1;
}
```
Expected: `Q25829 orelse_is_try` at `src/main.qz:3:21` (the `orelse` word; the column is proposed, no check has run); the message says the code hands the case on as it is and that is what `try` says.

Fix (`accept/`): write `let v = try slot(k);`; `orelse return <value>` stays legal (it says something else).

Source authored for this case from the examples of decision N14-M241; nothing here has been run.
