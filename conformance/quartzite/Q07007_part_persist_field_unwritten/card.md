### Q07007 part_persist_field_unwritten
Status: current

Rule: persist field read without write or waiver (quartzite 12.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2) (a part with a `config persist(..)` field). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
