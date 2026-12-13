### Q33602 commit_after_event
Status: current

Rule: `<writer>` may end `<t>` after `<event>`; its commit lands one period late; tighten the deadline to `<d>` (20.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: needs a writer whose response time exceeds its commit event window; the RTA inputs (profile costs) are not in the fixture. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
