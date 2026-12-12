### Q07125 security_state_not_fixed
Status: current

Rule: `<part>` has a security extension enabled by option `<key>` and its regions are stated for the disabled state; write `fuses { <key>: off }` (quartzite 31.2.32). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
