### Q64501 budget_estimate_exceeded
Status: current

Rule: the cycle estimate of a masked region exceeds the `budget` of its `lock` (21.1, 27.4; decisions N14-Q215, N14-L468). Layer: quartzite stage 6 (LIR); it is found by `qz build`, not by `qz check`, because the region is priced from the lowered LIR.

Refusing source (`refuse/src/main.qz`): `tally` shares `ntasks` with the more urgent `urgent` (deadline 5ms against 10ms), so its lock body of two accesses is one masked region (`BASEPRI` raised to the ceiling, then restored), and `budget 10ns` is under two cycles of the 170 MHz core:
```quartzite
task tally(n: shared u8) {
    lock n budget 10ns { n +|= 1; }
}
```
Fix (`accept/`): a budget the region fits, `budget 5us`. The build then prints the region line, `lock ntasks in ctx.tally: masked at BASEPRI <v>, budget 0.000005 s, estimate <lo>..=<hi> cycles at 170000000 Hz (lir x thumbv7em cycle rows, estimated; not a bound)`.

Run by `crates/quartzite/qz/tests/pwm_cases.rs` (`a_lock_region_is_priced_and_a_budget_it_exceeds_is_refused`) on the board of `examples/bldc_esc`.

Limit: the rows of the `instructions` record are an estimate from the Thumb shape the native backend emits (every value in a stack slot); the rows are not verified against the TRM text. An operation class with no row prints `estimate: none (<class> has no cost in <arch>)` and is not refused. This amends N14-Q214 (an estimate is never an error) for a `lock` that states its own `budget`: the author asked for the bound.

Test:
```toml
schema = 1
code = "Q64501"
slug = "budget_estimate_exceeded"
emitter = "quartzite"
stage = 6
[[refuse]]
at = "src/main.qz:3:5"
message_contains = ["exceeds budget"]
witness = {}
[accept]
allow = []
```
