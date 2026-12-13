### Q34233 wait_waker_loop_retries_call
Status: current

Rule: untimed wait whose every remaining waker release can run forever in a loop with no trip bound that retries a fallible call other than a start of the waited source (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: wait-liveness check C1 (21.1): the predicate is a path property over the wait-for graph (waker loops retrying a call); a minimal refusing program needs a waker set the defining section does not exemplify, and every attempt here also meets a neighbouring C1 code with no stated precedence (D6). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
