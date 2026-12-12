### Q22205 storage_history_unlocked
Status: current

Rule: `storage_history` of `<program>` is not locked; run `lithos lock quartzite:<program>.storage_history` and commit before tagging the next release (quartzite 25). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): emitted from a later tier (Severity column; Card `C (v0.5)`): no v0 workspace can emit it, a v0 compiler reports the tier code of its stage first. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
