# 41.13 Guarantees, assumptions, report, diagnostics

Status: current

- **Zero-waiver for a kernel-profile build** means zero counted waivers (A5 is a printed premise, 39): no ordering waiver (written, or implicit under 41.5), no `assume(bound: n, ..)`, no `unsafe` site (27.4); the open-world and foreign lists are assumptions (A10), printed. On a profile with `cores: N > 1` the spin clause of A11 is a printed assumption, not a waiver (the cross-core spin term, which 21.3 does not analyse, counted by `cross_core_locks`): a zero-waiver G8 or G6 claim on such a build is a claim for the analysed per-core rows under A5 and that clause. A build with any of these is counted and proves G15 only up to it. G15 (39.2) is proved for the analysed contexts; a `best_effort` context carries no time or progress claim, and the report counts it (`best_effort_contexts: 3`). A program with `best_effort` contexts may still claim every guarantee for its analysed contexts only.
- **Report lines:** `memory_model: lkmm@58161ead29e5 (mcu subset)`; `ordering: 4 lockfree objects, 17 marked accesses, 3 fences`; `ordering_waivers: 1 (hand protocol: rx_ring; 1 implicit)`; `ordering_sites: head 3, a 2`; `ordering_evidence: 1 litmus`; `cross_core_locks: 3 (spin outside the RTA, A11)`; `dep loads lowered to acquire: 2`; `lock classes: 5, edges 4`; `hold: pi_mutex`; `best_effort_contexts: 3`; `foreign_assumptions: 14 functions, 3 conventions`; `open_world_extension_points: 2`.

| Code | Slug | Path |
| --- | --- | --- |
| `Q29101` | ordering_unspecified | an operation on a `lockfree` object with no ordering word |
| `Q29102` | ordering_word_not_admitted | an ordering word the operation does not admit |
| `Q29103` | mixed_plain_marked_access | a plain access to a `lockfree` object |
| `Q29104` | rcu_domain_mismatch | the region's domain is not the slot's |
| `Q29105` | ordering_no_hw_lowering | a fence or marked access reachable from two cores, no lowering fact in the profile |
| `Q29106` | ordering_table_row_unverified | the lowering would come from a fence-table row with no passing litmus evidence |
| `Q29107` | ordering_single_core_lowering_missing | marked access, RMW or fence on a single-core profile without `ordering_lowering: compiler_barrier` |
| `Q29201` | extern_convention_missing | an `extern` wrapper with no errno or errptr convention |
| `Q29202` | provenance_from_integer | a `raw<T>` made from an integer outside `region.at` |
| `Q29203` | extern_contract_incomplete | a 41.10a function or block without `budget`, `stack`, `effects`, `uses`, `lib` or `ram` (41.10a) |
| `Q29204` | extern_export_unreached | an `export "C" fn` no foreign `calls(..)` lists (41.10a) |
| `Q84421` | extern_object_escapes | a linked object defines or references what 41.10a forbids (41.10a) |
| `Q84422` | extern_header_mismatch | a 41.10a declaration that disagrees with its header (41.10a) |
| `Q34019` | effect_waits_in_deferred | 41.2 |
| `Q34020` | effect_sleeps_in_deferred | 41.2 |
| `Q34021` | effect_waits_in_nmi | 41.2 |
| `Q34022` | effect_sleeps_in_nmi | 41.2 |
| `Q34023` | effect_spins_in_nmi | 41.2 |
| `Q34024` | effect_allocs_in_nmi | 41.2 |
| `Q34025` | effect_waits_in_percpu | 41.2 |
| `Q34026` | effect_sleeps_in_percpu | 41.2 |
| `Q34027` | effect_waits_in_rcu_read | 41.2 |
| `Q34028` | effect_sleeps_in_rcu_read | 41.2 |
| `Q34029` | fnptr_effect_exceeds_type | an implementation outside a fn-pointer type's written effects |
| `Q34115` | nmi_shared_not_lockfree | 41.2, 41.5 |
| `Q34116` | lock_order_cycle | 41.4 |
| `Q34117` | lock_class_undeclared_nesting | 41.4 |
| `Q34118` | lock_same_class_unordered | 41.4 |
| `Q34119` | fnptr_acquires_undeclared | 41.3, 41.4 |
| `Q34120` | nmi_lockfree_too_wide | 41.5 |
| `Q34121` | cross_profile_lock_protocol | 41.4 |
| `Q34122` | fnptr_called_outside_inside_list | 41.3 |
| `Q39101` | plain_access_race | a plain access with neither lock nor ownership |
| `Q43207` | dma_buffer_device_owned | a read of a `DeviceOwned` streaming buffer |
| `Q49101` | dependency_chain_broken | 41.5 |
| `Q49103` | rcu_borrow_escapes_read | 41.7 |
| `Q49104` | rcu_retired_released_early | 41.7 |
| `Q49105` | percpu_borrow_escapes | 41.6, 41.8 |
| `Q49201` | intrusive_released_while_linked | 41.6, 41.8 |

Reused unchanged: `Q25802 fallible_used_as_plain`, `Q34007 effect_sleeps_in_lock` (sleeps in a lock), `Q34101 shared_access_outside_lock`, `Q43005 linear_value_used_twice`, `Q43007 handle_not_given_back`, `Q44101 shared_refinement_outside_lock`, `Q45801 fallible_unconsumed`, `Q29002 pool_exhaustion_unhandled`, `Q49001 sys_mmu_maintenance_unproved`, and the stage gates.

