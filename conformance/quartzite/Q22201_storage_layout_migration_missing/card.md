### Q22201 storage_layout_migration_missing
Status: current

Rule: versioned layout without migration (quartzite 25). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): section 25 does not show where `migrate(from: n)` is written (in the layout body, as a function, or beside it), so the accept source cannot be spelled (D11). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
