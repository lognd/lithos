### Q01202 device_sticky_status_uncleared
Status: current

Rule: sticky status read as current without a dominating clear (quartzite 12.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2) (a profile `sequence` and a `sticky clear_on(start)` field). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
