### Q07121 fact_clock_node_missing
Status: current

Rule: `<peripheral>` hangs off clock node `<node>`, which `<part>.qzf` does not declare; add it to the `clock` declaration (quartzite 16.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
