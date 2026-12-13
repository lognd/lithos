### Q34238 wait_waker_silenced_by_peripheral_stop
Status: current

Rule: untimed wait whose every remaining waker source is silenced by a release or stop of the peripheral that owns it, not re-enabled in the same function (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (peripheral release or stop); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
