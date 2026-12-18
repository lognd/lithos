### Q22201 storage_layout_migration_missing

Status: current

Rule: a `compat backward` layout at version `n` writes "at least the clause `migrate(from: n-1)` for a layout at version `n`, and one per further earlier version it reads; it reads exactly `n` and the `from:` versions, a record of any other version parses as `error.Version(found)`, and each clause maps straight to version `n` (decision N14-L725)" (quartzite 25). A `from: 1` clause alone does not stand in for `from: 2`: clauses do not chain.

Refusing source (`refuse/src/main.qz`):
```quartzite
layout Settings: le version 3 compat backward checksum crc32 store two_slot {
    gain: u8, trim: u8,
    migrate(from: 1) { gain: 1, trim: 0 },
}
```
Expected: `Q22201 storage_layout_migration_missing` at `src/main.qz:1:1` (the layout), naming the missing version 2.

Fix (`accept/`): add the clause `migrate(from: 2) { .. }`, which maps a version-2 record straight to version 3.

Test:
```toml
schema = 1
code = "Q22201"
slug = "storage_layout_migration_missing"
emitter = "quartzite"
stage = 2
[[refuse]]
at = "src/main.qz:1:1"
message_contains = ["Settings", "2"]
witness = {}
[accept]
allow = []
```
