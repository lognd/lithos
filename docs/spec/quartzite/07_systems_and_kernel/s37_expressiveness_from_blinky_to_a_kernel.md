# 37. Expressiveness: from blinky to a kernel

Status: current

## 37.1 The ladder

The firmware profile of sections 3-33 holds eight constraints for provability: no heap (C1), no recursion (C2), closed-world indirect calls (C3), static contexts (C4), one owner per resource (C5), no dynamic loading (C6), no undefined behavior (C7), every failure typed or unrepresentable (C8); a firmware build that links foreign C (41.10a) holds C5 and C7 only for its own code, and its foreign part rests on A10 (39). The evidence from systems that tried to build kernels under strong static guarantees says where that set holds and where it must bend:

| System class | C1-C8 | What the cited systems did |
| --- | --- | --- |
| Blinky, super-loop | all hold | nothing to relax |
| RTIC-style static app | all hold; SRP from declarations | RTIC: tasks, priorities and resources declared at compile time; one trust domain, no isolation |
| **Hubris-class microkernel** | all hold with three additions: typed asm intrinsics, an `unsafe`/trusted core, restart as a typed event | Hubris: fixed task table, no kernel allocation, MPU regions laid out at build time, synchronous IPC typed by IDL, supervisor restarts in place; dynamic tasks rejected so total behavior and worst-case cost are known at build time |
| Tock-class with dynamic apps | C4, C6 relaxed behind an MPU boundary; C1 relaxed to per-process fallible allocation (grants); C3 open only at the process boundary | Tock: static kernel, dynamic processes, grants allocated from the process's own region so exhaustion is local, capability types gate privileged operations; "Ownership is Theft" found single ownership needed a take/return primitive for interrupt-shared state |
| seL4-class | C1 moved to user-level retype under capabilities; C4, C6 relaxed for user processes; MMU as typed objects; a restricted C subset | seL4: no kernel allocation, iterative long operations with preemption points, proof assumptions listed (compiler, hardware, boot stubs, TLB/cache maintenance, DMA, single core) |
| Linux-class | C1, C3, C6 violated in the core; C2 policed by review and a small stack | slab/buddy allocators, open-world ops tables and modules, bounded recursion by convention, lockdep as a runtime lock-order checker, RCU |

Ada Ravenscar (no dynamic tasks, no dynamic priorities, no select, no ATC) is the profile every high-integrity schedulability analysis wants, and it is this ladder's second rung; Zephyr and FreeRTOS both grew a static-allocation mode for certification customers, which is the same rung reached from the other side.

## 37.2 Verdict

The firmware profile reaches the **Hubris-class microkernel** with the three additions listed. A `#![profile(systems)]` module kind admits the relaxations below, each behind an explicit marker and its own code (named per item).

- **Tier.** The systems profile is tier v1 (section 0.5 tiers: v0, v0.5, v1). In v0 and v0.5 every construct of this section parses and types and is refused by the tier gate of the stage that meets it (`Q10001 tier_construct_not_in_tier`, `Q20001 tier_type_feature_not_in_tier`), worded `<construct> (37.2) is not in tier v0.5; added in v1`.
- **Granularity.** The profile is chosen per module (`#![profile(systems)]` at the head of the module, as `#![profile(kernel)]` is, 41.0), and each relaxation is additionally written per item with its marker: a module that declares the profile and writes no marker relaxes nothing, and a marker in a module without the profile is refused with the tier gate. Rationale: the module fixes which discipline applies, as for the kernel profile's lock discipline (41.4), and the per-item marker keeps every relaxation visible at its site.

- **(a) Typed fallible allocation**: `pool<T, N>` with per-owner quotas and `take() -> ?T`; a slab per type; exhaustion is a typed outcome (`Q29002 pool_exhaustion_unhandled` if unhandled), never a panic. "No runtime errors" becomes "every error is a value", which is C8, not an absence.
- **(b) Bounded recursion**: `#[recursion(variant: expr)]` with a decreasing measure (SPARK's `Subprogram_Variant`) and the depth entering the stack bound (`Q39001 sys_recursion_variant_missing` without it). seL4 chose iteration with preemption points instead; both are admissible.
- **(c) Sealed indirect calls**: `dyn Trait` tables whose implementor set is closed per build (`Q39002 sys_indirect_call_unsealed` outside it); open-world extension only across a domain boundary (h).
- **(d) Task pools**: `spawn` from a declared slot pool with fixed count, frame, level and budget, `spawn -> ?Handle`, each slot a 21.3 row (Ravenscar's and Hubris's model; 20.1, `Q34622 timing_spawn_slot_budget_missing`, `Q34812 interarrival_spawner_rate_unknown`).
- **(e) Typed asm intrinsics**: a per-architecture set with declared clobbers, register and memory effects (`Q29001 sys_asm_clobber_undeclared`), plus a `trusted` module kind whose obligations (what it assumes about hardware) are listed in the report; seL4's boot and entry stubs are the precedent for how small this layer can be.
- **(f) Page tables and MPU regions as typed owned objects** with a TLB/cache-maintenance obligation (`Q49001 sys_mmu_maintenance_unproved`) that the language cannot prove, only require (seL4 and House are the precedents).
- **(g) No varargs**: `print("{x}")` is already format-checked; `defmt`-style formatting on the host is the std form for logging.
- **(h) Domain boundaries**: dynamic loading only into an MPU/MMU-isolated domain reached through typed messages (`Q39003 sys_cross_domain_reference`); the guarantee for loaded code is "the core survives", never "the extension has no errors".
- **(i) Faults versus errors**: Midori's split, already section 23: a fault abandons the context (restart or reset), an error is a value.
- **(j) Per-core state**: `percore T` as an extension of single ownership (21.1).

Where the wall is: open-world extension and dynamic loading (the compiler cannot prove code it has not seen), demand-driven allocation at scale (provable only as "no unhandled failure"), and the hardware/concurrency boundary (MMU, TLB, DMA, device behavior, multicore memory models are proof assumptions in every verified system). Recreating the Linux kernel as a *system of such domains* is reachable in principle; recreating it with a whole-system "no runtime errors" claim is not, for reasons that are not about Quartzite. Section 41 states what a kernel-profile build proves and what stays a listed assumption.

## 37.3 Card

**B37.1 -- Rust-for-Linux's allocation.** Rust-for-Linux: `alloc` with fallible `try_*` APIs and GFP flags because panicking on OOM in kernel code was rejected outright. (No mined commit; rule from 37.2 (a).)

Rust (userland habit): `let v = Vec::with_capacity(n);   // aborts on OOM`
Quartzite firmware profile: there is no heap; `pool.take()` is `?T`. Systems profile: `let v = slab.take(n) orelse return error.NoMem;` -- `Q29002 pool_exhaustion_unhandled` if the `?T` is used unhandled.
Why: the kernel community's rule is C8 stated for allocation; the systems profile does not add a way to violate it.

---
