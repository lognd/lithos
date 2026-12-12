### Q10319 spelling_waiver_assume_access
Status: current

Rule: assume_access(k, because:) instead of assume(access: k, because:) (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the access waiver names a key `k` whose kinds and site (which access, on which handle) 0.1 and 27.4 do not state, so neither `assume_access(k, ..)` nor its fix can be placed (D7). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
