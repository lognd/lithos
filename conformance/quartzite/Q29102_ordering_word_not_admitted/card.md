### Q29102 ordering_word_not_admitted
Status: current

Rule: ordering word the operation does not admit (41.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared head: u32 lockfree;                // SPSC ring index (41.15 worked shape)
fn poll(head: shared u32 lockfree) -> u32 {
    let a = head.load(.acquire);
    head.store(a +% 1, .acquire);
    a
}
```
Expected: `Q29102 ordering_word_not_admitted` at `src/main.qz:4:24`.

Fix (`accept/`): write a store ordering, `.release` (41.5 table: `x.store(v, .once | .release)`).

Why this source: The worked shape of quartzite 41.15 (`_examples/invalid/s41_103.qz`), one case per code; `a +% 1` as in `Q29101 ordering_unspecified`.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
