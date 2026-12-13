### Q34120 nmi_lockfree_too_wide
Status: current

Rule: lockfree object named by an nmi fn wider than one instruction or accessed by a multi-instruction RMW (41.2, 41.5). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: systems or kernel profile construct (nmi fn and lockfree width, 41.2); the case conventions give no workspace on such a profile (the CARDS prelude is the esc_a firmware program). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
