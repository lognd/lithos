### Q34204 loop_unbounded_in_lock
Status: current

Rule: unbounded loop in a lock body (21.1, 21.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: a loop in a `lock` body is also `Q34008 effect_spins_in_lock` (a loop with no trip bound is `spins`, 15.1); no precedence stated (D5). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
