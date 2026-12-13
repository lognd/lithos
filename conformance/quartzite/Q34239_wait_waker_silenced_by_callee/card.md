### Q34239 wait_waker_silenced_by_callee
Status: current

Rule: untimed wait whose every remaining waker source is silenced by a call of a function whose inferred effects write its enables field or release or stop its peripheral (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (callee effects on enables); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
