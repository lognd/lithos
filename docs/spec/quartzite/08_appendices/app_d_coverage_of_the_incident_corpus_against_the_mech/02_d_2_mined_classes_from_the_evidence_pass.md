# D.2 Mined classes from the evidence pass

Status: current

Up: [08 Appendices](../README.md). Prev: [D.1 Incident rows](01_d_1_incident_rows.md). Next: [D.3 Bug-class cards](03_d_3_bug_class_cards.md).

Status as in D.1. Classes N1-N19 are mined from verified commits (Appendix E.5); `[title]` marks a citation whose commit title alone was read.

| N | Class | Verified commits | Mechanism | Status |
| --- | --- | --- | --- | --- |
| N1 | write-to-effect latency: posted writes, NVIC disable latency, status that sets later | zephyr@c66250f5b, Marlin@0566badc, linux@24f4423cbc, embassy@07cdeef8 [title] | `effect after` profile fact; generated barrier or read-back (17.1, B17.6) | C (given the profile fact; its absence is `Q07105 fact_effect_latency_missing`) |
| N2 | mask passed where a bit position is expected | linux@4cbe530c02, avr-libc@ebbed45 | named fields in user code; `Q92002 bundle_bit_operand_mismatch` on bundles (18, B18.3) | C |
| N3 | edge-triggered input on a level or OR'd source | hubris@aa843e7, zephyr@002424d7a | `Q03307 arrow_edge_on_level_source` from netlist + part output kind; level arrow (22.3, B22.5) | C |
| N4 | if / else-if over co-set status flags | embassy@1b36829e, zephyr@3c80b15ae | flag snapshots are sets; `Q25901 dispatch_else_if_chain`, `Q45902 dispatch_exit_skips_test`, `Q45909 dispatch_open_set_pattern`, `Q45901 dispatch_subset_to_wildcard` and `Q45903 dispatch_member_untested` on paths (early `return` and overlapping set patterns too; exhaustive exact set patterns only, every enabled member tested on every path, one read per dispatch, no escape) (6.1, B6.3) | C |
| N5 | reading one register clears a flag in another | PX4@bd62df5e, RIOT@27265095, PX4@cacf8214 | `clear_by(read R)`, `triggers`; ordered generated reads; `Q01201 channel_clear_by_read_same_transaction` (12.3, B12.7) | C |
| N6 | timer preload: compare or period written mid-period | PX4@0705d6c8, PX4@76895af6, embassy@dcd4e638 [title], embassy@66296f67 [title] | `takes_effect`; `Q51011 timer_immediate_store_running_output`; preload by default (13.1, B13.6) | C |
| N7 | interrupt enabled before its handler's state | zephyr@34d804451, zephyr@17db8f797, zephyr@208541dc0 | init before unmask; reinit inside the ceiling on restart (20.2, B20.6) | C |
| N8 | sticky status latched by a previous transaction | hubris@c4bfc5f, embassy@51d15d67 | `sticky clear_on(start)`; `Q01202 device_sticky_status_uncleared` (12.3, B12.8) | C (given the profile fact) |
| N9 | supervised restart without escalation | hubris@4cb9edd, hubris@43e13b9 | `restart(max: .., within: .., then: ..)`; policy-required (23.3, B23.4) | C |
| N10 | unsigned age from timestamp capture order | ArduPilot@0b7a56e2f, PX4@16f8adb4, PX4@30946585 [title] | `Q44801 age_across_snapshots` across snapshots; `age_of`; clock kinds (13.1, B13.7) | C |
| N11 | stale instruction cache around self-programming | zephyr@4867c56a5, TF-M@a68b811 | `program requires(icache..)`; generated in `store`/`image` (25, B25.3) | C for generated paths; `unsafe` sequences counted |
| N12 | register access width | zephyr@9cba85bb8, zephyr@faba1100e, betaflight@7a0d3e73 | `access { .. }` per register; `Q51302 reg_access_width_undeclared` (17.1, B17.7) | C |
| N13 | clock enable latency, cross-domain gating | zephyr@9bf0a24f2, TF-M@a1e268b | `effect after` on the enable; `gated_by` typestate (17.1, 19.1, B17.6) | C |
| N14 | narrow counter vs wider length or count field | ArduPilot@5c9467044, zephyr@29719b830, embassy@7e3881fc [title] | intervals; DMA count field typed (3.1, B3.7) | C (no new rule) |
| N15 | logical vs bitwise operator | zephyr@9493af937, betaflight@4c9c8106, linux@4d2b036994, PX4@868a8841 [title] | grammar rule 10 (2.0, B2.5) | C |
| N16 | errno sign errors | zephyr@4fb675be7, zephyr@f43f28809 | typed outcomes; firmware has no kernel `extern` surface and no status conventions in the contract form (41.10a, decision [33.58](../../05_build_policy_and_semantics/s33_decision_index.md)) | C in Quartzite code; O at a C shim, in the contract form (41.10a: a foreign `i32` status is a plain integer) and until the v1 kernel profile's conventions (41.10) |
| N17 | driver shadow desynchronized by a device reset | PX4@3419fa66 (hubris@f9bbfa1 task-level analogue) | for banked register files: `bank via(..) entry unknown`, select dominating every access, written first at init (12.3, B12.4); other driver-side shadows: `mirrors(dev.field)` is v1 (decision [33.59](../../05_build_policy_and_semantics/s33_decision_index.md)) | C for banks; P otherwise |
| N18 | error flag that its handler never clears: interrupt storm | betaflight@b242fc10, zephyr@3f4014d80 *(verified)* | `enables or_of(..)` on enable fields; epilogue clears the enabled set (the members it observed, at the read that observed them, so N19 is not traded for N18); typed read errors (17.1, 20.2, B20.9); the bring-up plan's `enables` step tests the set by provoking every flag under each enable bit alone, so an omitted member fails it (28) | C (given the profile fact; its absence is `Q07106 fact_enables_set_missing`, a wrong one fails the rung where the member is provokable) |
| N19 | status read, then every flag cleared: a flag set between the read and the clear is lost | RIOT@dea25437, zephyr@002424d7a *(verified)* | the epilogue and the level-source tail clear only the observed members (right after the read that observed them); a written clear of an unobserved member in a dispatch is `Q45908 dispatch_clear_unobserved`; the bring-up step provokes a member after the read (20.2, 22.3, 28, B20.10) | C, except the window of a two-access hardware clear sequence, which is bounded and reported (31, decision [33.71](../../05_build_policy_and_semantics/s33_decision_index.md)) |

D.2 tally: 17 C (N1, N8, N11 and N18 conditional on profile facts the profile author must state; N19 except a two-access clear sequence's window), N16 C in Quartzite code and O at a v1 C shim, N17 C for banked register files and P otherwise.

