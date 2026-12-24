### Q43103 typestate_exit_state_mismatch
Status: current

**Pending, not built** (no owner question). Kept under `_pending/`, which the lint and the runner skip, because no check emits `Q43103` yet; the stub of the same name stays in `conformance/quartzite/` until the check exists, then this case moves up and replaces it. The gap: quartzite 29 puts the check in stage 4 (QMIR, the ownership CFG with error edges), and nothing there tracks a handle typestate per exit. R2-03 built the parser, tree and formatter for `[S -> T]` and `, on E -> U` only ("no stage-4 check of arrows and exits is built from this row"), and no stage reads a header `&mut H[S]` against the state on each way out. Q43101 (the sibling operation check, same stage) is not emitted either.

Rule: a user function whose signature writes a bare state, `f: &mut Flash[Locked]`, promises `Locked` when the call starts and on every way out, error exits included (quartzite 19.1; R2-13: `[S]` means `[S -> S]`). A way out in another state is refused; the fix-it inserts the restoring `errdefer` when one infallible operation reaches `S`. Layer: quartzite stage 4.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn rewrite(f: &mut Flash[Locked]) -> void!FlashError {
    try unlock(f);
    try erase(f);
    lock(f);
}
```
Expected: `Q43103 typestate_exit_state_mismatch` at `src/main.qz:3:5` (the `try` whose error exit leaves `f` in `Flash[Unlocked]`), message `rewrite leaves f in Flash[Unlocked] on error; add errdefer lock(f)`.

Fix (`accept/`): `errdefer lock(f);` after the unlock restores `Locked` on the error exit; the ok exit already ends in `lock(f)`.

Why this source: the spelling of `unlock`, `erase`, `lock` and `FlashError` comes from the 19.1 prose example (`unlock(&mut flash) -> void!FlashError`, `errdefer lock(f)`); the sources assume those are in scope as the Flash handle operations. The span (the `try` site, not the parameter) is a recommendation: 19.1 gives the message and the fix, not the position. Neither is run by anything.
