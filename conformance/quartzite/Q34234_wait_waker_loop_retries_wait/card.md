### Q34234 wait_waker_loop_retries_wait
Status: current

Rule: untimed wait whose every remaining waker release can run forever in an inner retry loop with no trip bound whose exit is a wait outcome on an object with no closed-class wake action (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (inner retry loops on a wait outcome); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
