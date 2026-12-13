### Q34206 loop_unbounded_in_atomic
Status: current

Rule: unbounded loop in an atomic body (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
task spin() {
    var n: u8 = 0;
    atomic budget 2us { loop { n +|= 1; if n == 200 { break; } } }
}
run spin() background;
```
Expected: `Q34206 loop_unbounded_in_atomic` at `src/main.qz:3:25`.

Fix (`accept/`): give the loop a C6 trip bound: a `for` over an interval (21.3).

Why this source: 21.3 (decision N14-Q169): a loop with no C6 trip bound written in an atomic body is `Q34206 loop_unbounded_in_atomic` and never also `Q34011 effect_spins_in_atomic`.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
