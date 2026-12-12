### Q01203 device_bank_select_missing
Status: current

Rule: banked register accessed without a dominating bank select (quartzite 12.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2) (a banked device register map). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
