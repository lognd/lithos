### Q34218 await_cond_source_not_shared
Status: current

Rule: await c cond reading a mutable source that is not shared (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared level: u8 = 0;
task waiter(l: shared u8) {
    var limit: u8 = 1;
    limit +|= 1;
    await l.read() > limit within 1ms orelse return;
}
run waiter(level) background;
task setter(l: shared u8) { l.write(3); }
run setter(level) every 10ms deadline 10ms budget 5us;
```
Expected: `Q34218 await_cond_source_not_shared` at `src/main.qz:5:5`.

Fix (`accept/`): read only `shared` objects and immutable values in the cond (21.1 C5): bind the bound with `let`.

Why this source: 21.1 C5: the cond reads a shared object (so not `Q34214 await_cond_reads_no_shared`, which comes first by the 21.1 precedence) and a mutable local, which no wake action can reach.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
