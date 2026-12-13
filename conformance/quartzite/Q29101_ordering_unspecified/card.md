### Q29101 ordering_unspecified
Status: current

Rule: operation on a lockfree object without an ordering word (41.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared head: u32 lockfree;                // SPSC ring index (41.15 worked shape)
fn poll(head: shared u32 lockfree) -> u32 {
    let a = head.load();
    head.store(a +% 1, .release);
    a
}
```
Expected: `Q29101 ordering_unspecified` at `src/main.qz:3:13`.

Fix (`accept/`): write the ordering word, `head.load(.acquire)` (41.5: no default).

Why this source: The worked shape of quartzite 41.15 (`_examples/invalid/s41_103.qz`), split into one case per code (the fence carries both). Changed from the fence: `a + 1` is written `a +% 1`, since an exact `+` result stored into `u32` would be `R25001 narrowing_without_mode` (3.1), a second error the fence does not intend. The fence has no `#![profile(..)]` line and both codes are tier v0, so the case runs on the CARDS prelude.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
