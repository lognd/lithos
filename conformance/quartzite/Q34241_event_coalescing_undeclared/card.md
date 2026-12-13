### Q34241 event_coalescing_undeclared
Status: current

Rule: event whose signals can outpace its waiter, not declared coalesce (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: check C5 (21.1) needs the signaller rate against the waiter rate; the outpace computation is not given. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
