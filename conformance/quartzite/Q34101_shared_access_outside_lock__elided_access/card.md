### Q34101 shared_access_outside_lock
Status: current

Rule: shared access outside its lock (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared mode: u8 = 0;
task setter(m: shared u8) {
    m = 1;
}
run setter(mode) every 10ms deadline 10ms budget 5us;
```
Expected: `Q34101 shared_access_outside_lock` at `src/main.qz:3:5`.

Fix (`accept/`): write the elided form `m.write(1)`: one single-copy-atomic access with the lock's compiler-barrier semantics (21.1, decision N14-Q170 item 4).

Why this source: Second case of the code: the fix is the elided single access, not a `lock` block (the unqualified case). Decided rows only: N14-Q170 item 4 is applied, not awaiting confirmation.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
