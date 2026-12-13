### Q34230 wait_starter_exit_leaves_unstarted
Status: current

Rule: untimed wait whose started source is started only by a closed-class starter other than the waiter whose start error path merely exits, leaving the source unstarted (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (closed-class starter exit); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
