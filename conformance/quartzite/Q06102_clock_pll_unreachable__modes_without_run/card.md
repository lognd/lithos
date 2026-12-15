### Q06102 clock_pll_unreachable
Status: current

Rule: Q06102 clock_pll_unreachable. Construct under test: core clock from the board with four power modes and none named `run` (N14-Q284). Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair. Accept: the four modes map the MCU to `run` with one `sysclk`; the image equals the one of the `run` spelling. Refuse: that one `sysclk` has no clock tree; two distinct values are refused as not built.

Note (~EZ5QADW): the `run`-row clock reading of D5 is covered by `the_core_clock_is_read_from_the_run_state_rows` in crates/quartzite/qz/tests/examples.rs: four modes with none named `run` give one clock, two distinct clocks are `not built` (exit 3), and a clock the facet has no `clock_solved` entry for is `Q07121 fact_clock_node_missing`. The PLL-reachability row of this code (the solve of a clock tree) is not built, so the case stays a stub.
