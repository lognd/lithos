### Q22203 storage_layout_changed_same_version
Status: current

Rule: layout `<n>` differs from the locked release at version `<v>`; bump `version` and add `migrate(from: <v>)` (quartzite 25). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): emitted from a later tier (Severity column; Card `C (v0.5)`): no v0 workspace can emit it, a v0 compiler reports the tier code of its stage first. Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
