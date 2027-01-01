# 41.2 Context classes are property records

Status: current

A context class is a record `{ may_wait, may_sleep, preempted_by, irq: masked | unmasked | nmi, cpu: pinned | migratable, analysed: rta | best_effort }`. The firmware classes (task, handler, background, idle, supervisor, runtime) are fixed rows of one table, unchanged. The kernel profile adds four, each introduced by a qualifier before `fn` like `inside interrupt` fn:

| Class | Written | Waits, sleeps | Preempted by | Analysis |
| --- | --- | --- | --- | --- |
| thread (process context) | `inside thread` fn | both allowed | everything | `best_effort` |
| deferred (softirq, tasklet class) | `inside deferred` fn | neither (`Q34019 effect_waits_in_deferred`, `Q34020 effect_sleeps_in_deferred`) | handlers, `inside nmi` fn | `rta` when budgeted, else `best_effort` |
| non-maskable | `inside nmi` fn | none of `waits sleeps spins allocs` (`Q34021 effect_waits_in_nmi` to `Q34024 effect_allocs_in_nmi`) | nothing | `rta`; shared state only `lockfree` and no wider than one instruction (`Q34115 nmi_shared_not_lockfree`, `Q34120 nmi_lockfree_too_wide`) |
| entry (syscall, exception) | `inside entry` fn | trusted naked body, `#[contract(saves: all, stack: kernel, next: dispatch)]` | nothing | listed in A10 |

`lock`, `atomic`, `rcu_read` and `percpu` bodies are **regions** that narrow the record of the context they sit in (a region never widens it). `percpu` forbids `waits` and `sleeps` (`Q34025 effect_waits_in_percpu`, `Q34026 effect_sleeps_in_percpu`); `rcu_read` over a domain that is not an `srcu` domain forbids them (`Q34027 effect_waits_in_rcu_read`, `Q34028 effect_sleeps_in_rcu_read`). A `thread` context may run unbounded loops (the firmware `background` precedent, 21.3); a `deferred` context with a budget is an RTA row (partitioned, 41.6). The class words are Linux's (`thread`, `deferred`, `nmi`, `entry`), because ported kernel code and its reviewers already read them; the four kernel classes exist only under `#![profile(kernel)]` (41.0), so a firmware module that writes `inside deferred` fn is `Q10001 tier_construct_not_in_tier`. A `thread` context is `best_effort`, so the wait-liveness check C1 of 21.1 and the ceiling-based hold codes cover analysed contexts only (41.4, 39.4).

