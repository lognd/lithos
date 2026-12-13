### Q34015 effect_sleeps_in_budgeted_hold
Status: current

Rule: sleeps in a background hold body with budget c (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared m: u8 = 0;
shared ready: bool = false;
task fill(mm: shared u8, r: shared bool) {
    hold mm within 2ms budget 100us { sleep_until(r.read()); mm = 1; }
}
run fill(m, ready) background;
task setter(r: shared bool) { r.write(true); }
run setter(ready) every 10ms deadline 10ms budget 5us;
```
Expected: `Q34015 effect_sleeps_in_budgeted_hold` at `src/main.qz:4:39`.

Fix (`accept/`): sleep outside the hold body: a background task outside a `hold .. budget c` body is not armed (21.1).

Why this source: 21.1 total precedence: `Q34015 effect_sleeps_in_budgeted_hold` comes before `Q34111 hold_untimed_suspension`, so the untimed `sleep_until` in the budgeted hold body takes `Q34015` only. The hold spelling is the `Q34205 loop_unbounded_in_hold` case's.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
