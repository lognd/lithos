### Q34214 await_cond_reads_no_shared
Status: current

Rule: await c cond that reads no shared object (21.1). Layer: quartzite stage 3 (context graph: tasks, sources, modes, supervision).

Stub: a cond reading no shared object reads a constant, a parameter or a local; a local is also `Q34218 await_cond_source_not_shared`, a constant compare is also `Q29901 lint_decided_compare`; no precedence stated (D5). See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
