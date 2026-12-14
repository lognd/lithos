### Q34008 effect_spins_in_lock
Status: current

Rule: spins in a lock body (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared m: u8 = 0;
fn settle() { var n: u8 = 0; loop { n +|= 1; if n == 200 { break; } } }
task fill(mm: shared u8) {
    lock mm budget 5us { settle(); mm = 1; }
}
run fill(m) background;
```
Expected: `Q34008 effect_spins_in_lock` at `src/main.qz:4:26`.

Fix (`accept/`): bound the callee's loop, so `settle` has no `spins` effect (15.1).

Why this source: 15.1, 21.3 (decision N14-Q169): `lock` forbids `spins`; the spin is reached through the call, so the effect code applies and `Q34204 loop_unbounded_in_lock` does not.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
