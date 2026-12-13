### Q34123 error_dropped_on_return
Status: current

Rule: bare `orelse return` or `orelse {}` over `T!E` or `?T!E` in a periodic or interrupt context drops the error uncounted (23.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: defined only by its row, and the row's predicate (a bare `orelse return` over `T!E` in a periodic context) matches the spec's own accepted programs (section 1 `monitor`, CARDS `Q26502 saturation_unobserved`) (D4). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).

A case written to the recommendation of open question B6 (narrow the row to `orelse {}`) is under [_pending/Q34123_error_dropped_on_return](../_pending/Q34123_error_dropped_on_return/card.md) (ticket ~C2NSS8F); it is not decided.
