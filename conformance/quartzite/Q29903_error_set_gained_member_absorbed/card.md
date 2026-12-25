### Q29903 error_set_gained_member_absorbed
Status: current

Rule: a member an error set gained is absorbed by an existing `catch`, `error(e)` arm or `_` arm (23.1). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

The diff of the report prints `set changed: read_cfg gains Timeout (callers: 3; absorbed by catch: 2, by _: 1)`, and the message is `read_cfg gains Timeout; absorbed by catch at monitor:14 and by _ at log:31; name Timeout in a handler or write #[allow(error_set_gained_member_absorbed, because: .., expires: ..)]` (23.1 (e) and (g), decision N14-M267).

Stub: needs an accepted previous build report as the baseline (27.6); 11.11 gives no fixture form for a previous report. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
