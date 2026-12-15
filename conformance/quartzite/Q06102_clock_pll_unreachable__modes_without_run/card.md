### Q06102 clock_pll_unreachable
Status: current

Rule: Q06102 clock_pll_unreachable. Construct under test: core clock from the board with four power modes and none named `run` (N14-Q284). Slice 3 wave W3.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. It fails for its own reason: the construct above is not built. The task that builds it writes the pair. Accept: the four modes map the MCU to `run` with one `sysclk`; the image equals the one of the `run` spelling. Refuse: that one `sysclk` has no clock tree; two distinct values are refused as not built.
