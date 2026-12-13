### Q29107 ordering_single_core_lowering_missing
Status: current

Rule: marked access, RMW or fence on a single-core profile without ordering_lowering: compiler_barrier (41.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: systems or kernel profile construct (ordering_lowering on a single-core profile, 41.5); the case conventions give no workspace on such a profile (the CARDS prelude is the esc_a firmware program). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
