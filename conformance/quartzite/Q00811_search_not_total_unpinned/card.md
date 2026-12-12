### Q00811 search_not_total_unpinned
Status: current

Rule: stage-0 search with no total tie-break and no artifact pinning its result (quartzite 27.5, 27.6). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a carry or derived-artifact fixture (a `.lart` body, a producer, an accepted build report) whose contents 27.6 does not print for a minimal case (D4); also, no stage-0 search signature without a total tie-break is printed. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
