### Q34232 wait_waker_loop_polls_hardware
Status: current

Rule: untimed wait whose every remaining waker release can run forever in a loop with no trip bound that polls a hardware status (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (waker loops polling hardware status); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
