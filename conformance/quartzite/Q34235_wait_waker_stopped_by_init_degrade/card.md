### Q34235 wait_waker_stopped_by_init_degrade
Status: current

Rule: untimed wait whose every remaining waker context can be stopped for good by on_init_error degrade, without the waiter (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (`on .init_error -> degrade`); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
