### Q10322 spelling_panic_policy_reset
Status: current

Rule: panic policy `reset` instead of reset_system (quartzite 2.6, 23.3). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the panic policy is the `panic:` entry of `runtime { }`; the refusing source must write its own `runtime { .. }` block, and the CARDS.md prelude always writes the G.1 `runtime` block with no rule to omit it (it has one for `policy` and `supervise`), so the case would refuse with a duplicate block instead (D1). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
