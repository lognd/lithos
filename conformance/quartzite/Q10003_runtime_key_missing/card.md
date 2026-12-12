### Q10003 runtime_key_missing
Status: current

Rule: required `runtime` key `<key>` missing (the entries 20.4 requires for the services entered, 20.0; `fpu` and `cache` where the core has them) (quartzite 20.4). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the refusing source must write its own `runtime { .. }` block, and the CARDS.md prelude always writes the G.1 `runtime` block with no rule to omit it (it has one for `policy` and `supervise`), so the case would refuse with a duplicate block instead (D1). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
