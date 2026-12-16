### Q34101 shared_access_outside_lock
Status: current

Rule: a `shared` object is touched only inside `lock` or by its `read` and `write` methods (21.1, N14-L466). Construct under test: the assignment `n = 1;` to a `shared u8` parameter. Refuse: the name is touched outside any lock, `Q34101 shared_access_outside_lock` at the name. Accept: `n.write(1);`, one volatile-class store of the one byte object (21.1: the lock is elided for a single-copy-atomic width on one core).

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc` (the fragment follows the firmware preamble). The older sibling case `Q34101_shared_access_outside_lock` (a `lock` body and `+|=`) is still not run: `lock` is not read by this toolchain.
