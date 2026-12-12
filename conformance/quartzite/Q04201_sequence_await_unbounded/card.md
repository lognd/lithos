### Q04201 sequence_await_unbounded
Status: current

Rule: await in a profile sequence without within (quartzite 18, 12.3). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a part, architecture or IP-block fact (`.qzp`, `.qzf` or `.qzpatch`) that states the offending fact; CARDS.md Case layout gives a case workspace no fact-file slot and the esc_a part facts are not printed (D2) (a `sequence` with an `await` and no `within`; a program-level sequence is `Q10001 tier_construct_not_in_tier`, 18). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
