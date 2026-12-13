### Q34313 wdt_window_below_errored_gap
Status: current

Rule: alive bound below (n + 1) * T + J + R under alive_on_error .no (21.4). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs `on .error -> count(..)` with `max: n consecutive` and `alive_on_error .no`; the run-line spelling of both is not shown together. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
