### Q10347 watchdog_block_retired
Status: current

Rule: retired `watchdog .. check_in [..]` block (fix-it writes the `supervise` tree) (quartzite 21.4, 2.6). Layer: quartzite stage 1 (CST/AST).

Stub (`status = "stub"` in expect.toml): the retired `watchdog .. check_in [..]` block is never printed in full, so its refusing source cannot be spelled; 21.4 gives only the two keywords (D9). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
