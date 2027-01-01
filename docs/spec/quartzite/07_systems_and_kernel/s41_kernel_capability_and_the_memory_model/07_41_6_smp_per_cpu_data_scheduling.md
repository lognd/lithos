# 41.6 SMP, per-CPU data, scheduling

Status: current

`percpu name: T;` declares per-CPU storage; the only access is the region `percpu name as v { }`, which disables preemption (or migration) for its body and narrows the record to no-sleep (`Q34025 effect_waits_in_percpu`, `Q34026 effect_sleeps_in_percpu`); from a handler the region is free. A `&T` held past the region's end is a borrow escape (`Q49105 percpu_borrow_escapes`, the lexical rule of 19.1). Remote reads for aggregation only through `lockfree` fields: `name.remote(cpu).field.load(.once)`. `percpu` is kernel storage with preemptible access; `percore T` (21.1, 37.2 (j)) stays the firmware type, owned by one core's contexts and unreachable from the other, and is not sugar for it. A profile fact `cores: N` parameterizes `atomic` and `lock` lowering; `cores: 1` is the firmware case, constant. `regolith-sched` rows carry a processor field; **partitioned fixed-priority RTA per core** is the analysed case; global scheduling and `thread` contexts are `best_effort`.

