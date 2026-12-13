### Q27203 decision_rot3_err_bound_missing
Status: current

Rule: rot3 store checked while policy.rot3.err_bound is unset (14.3, 27.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: the CARDS prelude writes `rot3.err_bound: 8ulp`; the case needs its own policy block and a rot3 store, and the prelude adaptation for that is not stated. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
