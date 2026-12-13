### Q34247 wait_waker_dormant_for_good
Status: current

Rule: untimed wait whose every remaining waker context can be stopped by a mode that releases the waiter (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs modes (20.6) that release the waiter; the mode fence form and the prelude `keepalive` leaf interact, not shown for this path. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
