### Q08102 release_debug_policy_missing
Status: current

Rule: release variant without a declared debug-protection policy (quartzite 26, 27.2). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a minimal `--release` workspace; sections 26, 27.2 and 28 print no complete `variant release { .. }` block, so the other release-gate codes of an otherwise empty program are unknown (D5). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
