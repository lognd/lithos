# 41.12 Reservations in tier v0 (rule R)

Status: current

They accept no kernel construct in v0 and prevent rework when v1 opens the profile. Estimated cost ([R], a planning estimate): 2 to 3 developer-weeks, mostly V1 and V3.

| # | Reservation | Where |
| --- | --- | --- |
| V1 | the context-class property record (41.2) as the THIR and graph representation; firmware classes are rows; the effect-against-context table is keyed by properties | `qz` crate: graph and THIR schema |
| V2 | effect slots `acquires(L)`, `allocs(reclaim \| atomic)`, `user_access`, `rcu_read(D)`, `preempt_off` beside the ten of 15.1 | `qz` crate: effect lattice enum |
| V3 | LKMM-shaped LIR: an ordering tag on every shared, DMA and MMIO access (`plain locked once acquire release full device`), an RMW node with a `noreturn` flag, barrier nodes (`fence_full fence_read fence_write compiler_barrier before_rmw after_rmw after_lock`), RCU event nodes (`rcu_lock rcu_unlock sync_rcu sync_srcu`), and dependency edges (`addr data ctrl`) that every pass preserves, and a pass contract that no plain access moves across an acquire, release, full or compiler barrier or a fence in the direction its word forbids (41.5 (e)); firmware emits `plain locked device` | `qz` crate: LIR schema |
| V4 | address-space kinds `user io phys iova`; pointer-kind slot `ref own raw`; provenance slot; the `lockfree` qualifier; a lock-class slot on `shared`; an RCU-domain slot; the `percpu` storage class | `qz` crate: THIR type skeleton |
| V5 | the 14 clause words (41.1) recognized by position; **no reserved word** | `qz` crate: lexer, grammar |
| V6 | node kinds parsed and typed, each refused by the stage gate in v0: extern module, export fn, lockclass, percpu declaration and region, rcu_read region, `thread`/`deferred`/`nmi`/`entry` fn, module init and exit, `lock (..) by`, `effects(..)` | `qz` crate: AST |
| V7 | the scheduler row's processor field and `analysed: rta \| best_effort` | `regolith-sched` |
| V8 | report section names `memory_model:`, `ordering:`, `foreign_assumptions:`, `open_world_extension_points:`, `best_effort_contexts:`, `lock classes:` (empty in firmware) | `qz-report/1` |
| V9 | registry entries for every code of this section, with their tier | code registry (CODES.md) |
| V10 | a calling-convention and layout slot on fn and layout types (`qz` default, `c`) | `qz` crate: THIR |

