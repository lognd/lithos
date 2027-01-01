# 41.14 Interactions

Status: current

- **Units and quantities (7).** None, except that a `lockfree` integer or pointer is a plain-bit scalar (no quantity or interval refinement survives a marked load: the value is a copy, refined only after the load, as for any `shared` value outside its lock, `Q44101 shared_refinement_outside_lock`).
- **Shared state and timing (21).** `lockfree` is a `shared` qualifier: its ceiling is still computed (a marked access of an RMW wider than the single-instruction width is a masked region at it and enters `B_i` like an `atomic` body); the new class rows enter the same RTA; `deferred` and `thread` contexts add rows or are `best_effort`; `hold` in the kernel profile is not a ceiling and so is not in `B_i` (its inversion is the mutex's priority inheritance, outside 21.3, counted as `best_effort`).
- **Outcomes (23).** `Errno` is an error set; `?T!E` composes unchanged; a fault is the kernel's `BUG()` path in exported code. **Typestate and handles (19).** `Registration`, `Retired`, `Work`, `Ref`, `Mapped`, `Stale`, `Dma<..>[CpuOwned]` are linear handles or typestates under the existing rules (G3, G4); nothing new in the checker beyond the borrow region of `rcu_read` and `percpu`.
- **Waivers (27.4):** `assume(ordering, ..)` and `assume(bound: n, ..)`; **A4** (closed world) and **A11** (cores) are replaced in a kernel-profile module (per module, not per build) by `open_world_extension_points: n` with A10 and by the lock-class rule of 41.4 (A11 keeps its spin clause on `cores: N > 1`), and a build that mixes the profiles rests on both sets (41.4); the ordering waiver may be implicit (41.5).

