### Q01201 channel_clear_by_read_same_transaction
Status: current

Rule: channel reads a clear_by(read R) field and R in one transaction (quartzite 12.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2) (a device profile `channel` that reads a `clear_by(read R)` field and `R`). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
