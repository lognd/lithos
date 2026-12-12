### Q07117 fact_wake_latency_missing
Status: current

Rule: missing fact: `wake` of mode `<m>` on `<part>`; add `wake: lo..=hi` to the mode row (quartzite 21.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
