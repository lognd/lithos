### Q34015 effect_sleeps_in_budgeted_hold
Status: current

Rule: sleeps in a background hold body with budget c (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: a `sleep_until` in a background hold body with `budget c` is also `Q34111 hold_untimed_suspension` (21.1: a sleep_until in a hold is untimed); no precedence stated (D5). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
