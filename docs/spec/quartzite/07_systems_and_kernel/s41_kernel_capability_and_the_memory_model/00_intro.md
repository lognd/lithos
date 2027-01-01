# 41. Kernel capability and the memory model (reservations in v0; MCU memory model in v0.5; kernel profile in v1)

Status: current

Requirement: the language must be able to express a kernel of the Linux class (drivers, modules, schedulers, memory management, SMP) while **firmware for microcontrollers stays the focus**. Nothing here changes what a firmware program means, costs or proves. The thesis of 0.1 is kept, and each kernel need is expressed as one of the four categories, never a fifth: an unbounded loop (an event loop, a retry, a list walk) is allowed only in a `thread` context, which is `best_effort`, or in a region with a declared capacity or a counted `assume(bound: n, because: "..", expires: "..")`; dynamic allocation is a typed fallible outcome derived from the context; open dispatch is sealed per build or a domain boundary, counted; a weak ordering is one of the four std patterns of 41.5, which the compiler lowers with the right words, or a counted ordering waiver (written `assume(ordering, because: "..", expires: "..")`, or detected and counted implicitly). The rest of 37.2's wall stays a wall: what the hardware does (MMU, TLB, cache, device, multicore) is a listed assumption (A9, A10, A11), as in every verified system.

Pages in this section:

- [41.0 Tier placement and the gate](01_41_0_release_placement_and_the_gate.md)
- [41.1 Vocabulary added (no reserved word)](02_41_1_vocabulary_added_no_reserved_word.md)
- [41.2 Context classes are property records](03_41_2_context_classes_are_property_records.md)
- [41.3 Effects, fn-pointer types, and the callee-context problem](04_41_3_effects_fn_pointer_types_and_the_callee_con.md)
- [41.4 Lock classes, IRQ-safety by derivation, static order](05_41_4_lock_classes_irq_safety_by_derivation_stati.md)
- [41.6 SMP, per-CPU data, scheduling](07_41_6_smp_per_cpu_data_scheduling.md)
- [41.7 RCU-style read side and grace periods](08_41_7_rcu_style_read_side_and_grace_periods.md)
- [41.8 Raw memory, user memory, intrusive links, work items](09_41_8_raw_memory_user_memory_intrusive_links_defe.md)
- [41.9 DMA, IOMMU, MMIO at a runtime base, page tables, entry code](10_41_9_dma_iommu_mmio_at_a_runtime_base_page_table.md)
- [41.11 Modules, registrations, counts, allocation context](12_41_11_modules_registrations_counts_allocation_co.md)
- [41.12 Reservations in tier v0 (rule R)](13_41_12_reservations_rule_r.md)
- [41.13 Guarantees, assumptions, report, diagnostics](14_41_13_guarantees_assumptions_report_diagnostics.md)
- [41.14 Interactions](15_41_14_interactions.md)
- [41.15 Two worked shapes](16_41_15_two_worked_shapes.md)

Pages in 06_41_5_the_memory_model_lkmm:

- [41.5 The memory model: LKMM](06_41_5_the_memory_model_lkmm/00_41_5_the_memory_model_lkmm.md)
- [41.5 The memory model: LKMM (continued)](06_41_5_the_memory_model_lkmm/01_more_than_one_core_on_a_profile_with_cores_n_1_a.md)
