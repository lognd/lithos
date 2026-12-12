### Q07118 nvm_program_unreachable
Status: current

Rule: programming site on `<space>` needs its sequence to run from `<from>`, which this image cannot reach (`<why>`); move the store to another space, or use a bootloader that exports the entry (quartzite 24.1). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2) (an NVM space whose programming sequence must run from a space the image cannot reach). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
