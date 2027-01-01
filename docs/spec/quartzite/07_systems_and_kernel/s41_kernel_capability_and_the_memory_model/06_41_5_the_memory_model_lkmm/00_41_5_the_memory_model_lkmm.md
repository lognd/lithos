# 41.5 The memory model: LKMM

Status: current

- **Decision.** The Quartzite memory model is the **Linux kernel memory model (LKMM)**, not RC11. Quartzite owns its compiler, so it can **guarantee** what LKMM only assumes of GCC and Clang: no invented, duplicated, fused, split or re-read marked access, no dependency-breaking optimization, address, data and control dependencies preserved through lowering. Kernel work needs RCU and dependency ordering natively, which LKMM models and RC11 does not, and imported C kernel code then shares one model.
- **Reference.** The executable reference is `tools/memory-model/linux-kernel.{cat,bell,def}` at [B] linux@58161ead29e5 (cat sha256 prefix 250207709250d308). The facts below were read from those files; no rule of this section rests on a herd7 run. In it, marked = ONCE, ACQUIRE, RELEASE, MB, RMW and everything else is plain; `rcu_assign_pointer` is a RELEASE store and `rcu_dereference` a ONCE load; value-returning RMWs are fully ordered unless suffixed; preserved program order contains address, data and control dependencies (control to writes only); racing plain accesses raise `data-race`; plain and marked mixing on one location raises `mixed-accesses`; it has no `seq_cst`. The definition of the Quartzite memory model is **LKMM at the pinned reference**: the cat file is normative. The prose text and litmus slice of the MCU subset ship with it in v0.5, and the full prose text and litmus suite with the v1 kernel targets; both restate the cat file and never change it. Its out-of-thin-air story is weaker than RC11's and its definition is a cat file, not a language standard ([R]: how LKMM excludes out-of-thin-air values is taken from its documentation only, and 39.4 claims nothing beyond it); a program needing `seq_cst` writes `.full` RMWs or `fence(.full)` between accesses, and ported C11 code is translated.
- **Surface.** A `lockfree` qualifier on a `shared` (`shared seq: u32 lockfree;`): its only operations are marked, each with an **explicit** ordering word, no default (`Q29101 ordering_unspecified` when missing, `Q29102 ordering_word_not_admitted` when the word is not admitted by the operation):

| Quartzite | LKMM |
| --- | --- |
| `x.load(.once \| .acquire)` | READ_ONCE; smp_load_acquire |
| `x.store(v, .once \| .release)` | WRITE_ONCE; smp_store_release |
| `x.swap(v, o)`, `x.cas(old, new, o)`, `x.fetch_add(n, o)` with `o` in `.full .acquire .release .once`; the result is the previous value | xchg, cmpxchg, atomic_fetch_add and their `_acquire _release _relaxed` forms |
| `x.add(n)`, `x.bit_or(m)`, `x.bit_and(m)` (no ordering word, no result; `or` and `and` are reserved words, so the methods are `bit_or` and `bit_and`) | non-returning RMW, unordered |
| `fence(.full)`, `fence(.read)`, `fence(.write)` | smp_mb, smp_rmb, smp_wmb |
| `fence(.before_rmw)`, `fence(.after_rmw)`, `fence(.after_lock)` | smp_mb__before_atomic, __after_atomic, smp_mb__after_spinlock |
| `compiler_barrier()` | barrier() (no hardware effect) |
| `subscribe(slot)`, `publish(slot, v)` | rcu_dereference (ONCE load plus address dependency), rcu_assign_pointer (RELEASE store) |

