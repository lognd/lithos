# Q26506 `rate_step_below_grid`

Status: stub

Decision N14-L600 (ruling R4), lithos 4.12. A `rate_limit` rate times `ts` is floored to the grid of the output type `U`; a step below one grid unit (one LSB) is refused. Refused: a step of 0.7 LSB; rate 0; a negative rate. Accepted: a step of 1 LSB; a step of 1.6 LSB (floors to 1). Primary span: the rate value.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Nothing was run.
