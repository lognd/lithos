### Q34011 effect_spins_in_atomic
Status: current

Rule: spins in an atomic body (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn settle() { var n: u8 = 0; loop { n +|= 1; if n == 200 { break; } } }
task spin() {
    atomic budget 2us { settle(); }
}
run spin() background;
```
Expected: `Q34011 effect_spins_in_atomic` at `src/main.qz:3:25`.

Fix (`accept/`): bound the callee's loop, so `settle` has no `spins` effect (15.1).

Why this source: 15.1, 21.3 (decision N14-Q169): `atomic` forbids `spins`; reached through a call, so not `Q34206 loop_unbounded_in_atomic`.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
