### Q07116 fact_cycle_counter_missing
Status: current

Rule: missing fact: `cycle_counter` of `<arch>`; add `cycle_counter: dwt` or `none` to `<arch>.qzp` (quartzite 28.4). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
