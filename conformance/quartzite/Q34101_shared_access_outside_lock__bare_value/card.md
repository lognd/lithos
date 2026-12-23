### Q34101 shared_access_outside_lock
Status: current

Rule: as `Q34101_shared_access_outside_lock__bare_assign` (21.1, N14-L466). Construct under test: the name of a `shared u8` parameter read as a value (`last = n;`). Refuse: `Q34101 shared_access_outside_lock` at the name. Accept: the value written is a `static`, `n.write(last);`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
