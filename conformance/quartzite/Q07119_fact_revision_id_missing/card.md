### Q07119 fact_revision_id_missing
Status: current

Rule: missing fact: `<revision id register | input_settle>` of `<part>` (needed by `startup.identity: check`); add `revision_id { register, field, map }`, `revision_id: unreadable(source: "..")` or `input_settle: <dur>` to `<part>.qzf`, or write `startup.identity: unchecked assumed(..)` (quartzite 16.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
