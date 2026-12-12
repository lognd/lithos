### Q07122 architecture_unsupported
Status: current

Rule: `<arch>` states `<fact>`; no quartzite tier supports it (31.2.`<n>`) (quartzite 31.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
