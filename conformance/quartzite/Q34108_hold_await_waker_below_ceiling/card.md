### Q34108 hold_await_waker_below_ceiling
Status: current

Rule: await in a hold woken only by contexts at or below its ceiling (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs contexts at and below a hold ceiling; levels are derived (20.1) and the derivation is not given for a minimal program, so the case cannot place a waker below the ceiling with certainty. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
