### Q07124 core_not_held
Status: current

Rule: `<part>` core `<core>` starts by itself from option `<key>` and this program runs on one core; write `fuses { <key>: off }` (quartzite 31.1.31). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
