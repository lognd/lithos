### Q34008 effect_spins_in_lock
Status: current

Rule: spins in a lock body (15.1, 21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: a spin in a `lock` body is also `Q34204 loop_unbounded_in_lock` (21.3: the loop rule applies inside every lock body); no precedence stated (D5). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
