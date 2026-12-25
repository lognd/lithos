### Q10335 spelling_waiver_now
Status: current

Rule: .now(because:) instead of at: .now assumed(because:) (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the `.now` waiver sits on a timer store to a running output (`at: .now`, 13.1, stage 5); the store form on a claimed timer register is not printed for esc_a (D3). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
