### Q07115 fact_cache_line_missing
Status: current

Rule: missing fact: cache line size of cache `<cache>` of `<part>` (needed to sync `<item>`); add `line: n` to `cache <cache> { .. }` in `<part>.qzf` (quartzite 24.1a). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
