### Q34101 shared_access_outside_lock
Status: current

Rule: a `shared` object is touched only inside its `lock` (21.1, N14-L467); a lock body of more than one access that a more urgent context can split is one masked region (N14-L468). Construct under test: `tally` (deadline 10ms) and `urgent` (deadline 5ms) share `ntasks`. Refuse: `urgent` touches the object outside a `lock`, `Q34101 shared_access_outside_lock` at the name. Accept: both tasks lock; `tally`'s body of a load and a store is raised to the level of `urgent` (`mask_raise`, then `mask_restore` of the value the raise read), `urgent`'s lock is elided because no more urgent context names the object.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` on the board of `examples/bldc_esc`; the accept side is also built (`a_lock_region_is_priced_and_a_budget_it_exceeds_is_refused`) and its build report states the region.

Test:
```toml
schema = 1
code = "Q34101"
slug = "shared_access_outside_lock"
emitter = "quartzite"
stage = 3
[[refuse]]
at = "src/main.qz:6:5"
message_contains = ["ntasks"]
witness = {}
[accept]
allow = []
```
