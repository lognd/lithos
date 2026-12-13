### Q34204 loop_unbounded_in_lock
Status: current

Rule: unbounded loop in a lock body (21.1, 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared m: u8 = 0;
task fill(mm: shared u8) {
    var n: u8 = 0;
    lock mm budget 5us { loop { n +|= 1; if n == 200 { break; } } mm = n; }
}
run fill(m) background;
```
Expected: `Q34204 loop_unbounded_in_lock` at `src/main.qz:4:26`.

Fix (`accept/`): give the loop a C6 trip bound: a `for` over an interval (21.3).

Why this source: 21.3 (decision N14-Q169): a loop with no C6 trip bound written in a lock body is `Q34204 loop_unbounded_in_lock` and never also `Q34008 effect_spins_in_lock`; the effect code is for `spins` reached through a call. The task is `background`, so `Q34203 loop_unbounded_in_budgeted` does not apply.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
