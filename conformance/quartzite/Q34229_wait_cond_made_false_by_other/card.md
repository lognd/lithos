### Q34229 wait_cond_made_false_by_other
Status: current

Rule: untimed await c whose every remaining waker is a store whose cond another context makes false (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (cond made false by another context); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
