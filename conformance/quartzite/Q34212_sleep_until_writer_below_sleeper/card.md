### Q34212 sleep_until_writer_below_sleeper
Status: current

Rule: sleep_until whose cond has a writer other than the sleeper at or below its level (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs a `sleep_until` writer at or below the sleeper level; levels are derived (20.1) and not stated for a minimal program. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
