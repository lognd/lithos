### Q00808 producer_call_not_derived
Status: current

Rule: producer outside std.control and root finding called without `derived` (quartzite 27.6). Layer: quartzite stage 0 (fact DB).

Stub (`status = "stub"` in expect.toml): needs a producer outside `std.control` and root finding; 27.6 names no such producer by name, so the refusing call cannot be spelled (D4). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
