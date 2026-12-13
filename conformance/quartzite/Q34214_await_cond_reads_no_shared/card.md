### Q34214 await_cond_reads_no_shared
Status: current

Rule: await c cond that reads no shared object (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task waiter() {
    var n: u8 = 0;
    n +|= 3;
    await n > 2 within 1ms orelse return;
}
run waiter() background;
```
Expected: `Q34214 await_cond_reads_no_shared` at `src/main.qz:4:5`.

Fix (`accept/`): make the cond read a `shared` object another context writes (21.1 C5).

Why this source: 21.1 total precedence: `Q34214 await_cond_reads_no_shared` comes before `Q34218 await_cond_source_not_shared`, so a cond over a mutable local takes `Q34214` only (and an error outranks `Q29901 lint_decided_compare`).

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
