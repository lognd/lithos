### Q34101 shared_access_outside_lock
Status: current

Rule: a `shared` object is touched only inside its `lock` (21.1, N14-L467). Construct under test: `n = 3;` after the `lock n { .. }` block has closed. Refuse: `Q34101 shared_access_outside_lock` at the name, naming the parameter `n` and the object `ntasks`. Accept: the whole store inside the lock, `lock n { n = 2; }`, which is one volatile store of the one byte object (the lock is elided on one core for a single-copy-atomic width).

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`.
