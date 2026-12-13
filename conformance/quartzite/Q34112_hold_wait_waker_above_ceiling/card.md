### Q34112 hold_wait_waker_above_ceiling
Status: current

Rule: wait inside a hold with a direct waker above the hold ceiling (transitive) (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs three contexts on both sides of a hold ceiling (21.1 example `h`, `s`, `t`); levels are derived and not stated for a minimal program. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
