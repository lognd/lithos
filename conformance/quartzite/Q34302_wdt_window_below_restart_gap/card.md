### Q34302 wdt_window_below_restart_gap
Status: current

Rule: alive bound shorter than the gap across a restart (21.4, 23.3). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs a restartable task (`on .fault -> restart(..)`) and the restart gap computation (23.3), which uses supervisor costs not in the fixture. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
