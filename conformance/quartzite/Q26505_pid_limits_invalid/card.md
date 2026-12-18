# Q26505 `pid_limits_invalid`

Status: stub

Decision N14-L600 (ruling R4), lithos 4.12. The `limits` of a `pid` are exact values on the grid of the output type `U` with `lo <= hi`. Refused: a limit off the grid of `U`; `lo > hi`; a toleranced end (an interval, not an exact value). Accepted: `lo = hi`; a zero that lies outside the limits. Primary span: the offending limit.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. Nothing was run.
