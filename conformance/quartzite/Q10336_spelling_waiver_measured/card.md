### Q10336 spelling_waiver_measured
Status: current

Rule: measured(because:) or timing: measured assumed(..) instead of timing: measured (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the spelling `timing: measured assumed(..)` is an entry of `runtime { }`; the refusing source must write its own `runtime { .. }` block, and the CARDS.md prelude always writes the G.1 `runtime` block with no rule to omit it (it has one for `policy` and `supervise`), so the case would refuse with a duplicate block instead (D1). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
