# S47N490 -- package A-Q (quartzite s38, 19): decision rows
Status: current

Ticket ~S47N490, r3 plan package A-Q. Source: vet_quartzite items 15 and 16. Both claims were
checked against the spec before editing and both are confirmed. Rows below are for DECISIONS.md
(Wave C applies them). No code is added, changed or retired; CODES.md is unchanged.

## Confirmation

| Row | Claim | Verdict | Evidence |
|---|---|---|---|
| N14-Q184 | s38 says `stateful` is refused in `interrupt fn` | CONFIRMED | s38 row "long work in an ISR" read "`waits`, `fpu` and `stateful` refused in `interrupt fn`". 15.1 and 20.2: `interrupt fn` forbids `waits spins allocs sleeps`, and `fpu` unless `runtime { fpu: save_in_isr(true) }` (`Q34001`..`Q34005`). 15.1: `stateful` is refused only when called from two contexts, `Q34103 stateful_fn_two_contexts`, unless the state is `shared` and locked. |
| N14-Q185 | 19 ring text says no rule bounds the hold, yet `Q34511` refuses it | CONFIRMED | 19 `ring<T, N>` bullet read "A stated cost of this edition: no rule bounds the hold"; the Decided rules paragraph of the same file (N14-Q173) and the s32 stage 3 row state the RTA obligation and `Q34511 ring_hold_exceeds_half_period`. |

## Decision rows

| ID | Decision | Reason | Where |
|---|---|---|---|
| N14-Q184 | The s38 row "long work in an ISR; `printf` from an ISR" states the 15.1 rule: `waits`, `spins`, `allocs`, `sleeps` and unsaved `fpu` are refused in `interrupt fn`; `stateful` is not refused there; a `stateful` function called from two contexts is `Q34103 stateful_fn_two_contexts` unless its state is `shared` and locked. No rule changes; s38 is brought in line with 15.1 and 20.2. | s38 contradicted 15.1, and 19 and app G put state in an `interrupt fn` | quartzite s38 |
| N14-Q185 | The 19 `ring<T, N>` bullet no longer says "no rule bounds the hold". It says: the hold is bounded at build time by `Q34511 ring_hold_exceeds_half_period` (N14-Q173); the stated cost of the edition is only that a hold past the bound in the field (a wrong RTA input) is detected late, by `Overrun` at the next take. No rule changes; wording only. | the bullet predated N14-Q173 and contradicted the Decided rules paragraph below it | quartzite 19 |

## Files

- Edited: `docs/spec/quartzite/07_systems_and_kernel/s38_approachability_the_sub_optimal_choices_people_m.md` (one table row).
- Edited: `docs/spec/quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md` (`ring<T, N>` bullet).
- Not edited: `docs/spec/quartzite/06_diagnostics/s32_error_codes/04_stage_3/01_q30001_tier_context_feature_not_in_tier_context_.md`; its `Q34511` row already matches N14-Q173.

## Notes for Wave C

- The plan lists A-Q files under 04_execution_model and 06_diagnostics; s38 is under 07_systems_and_kernel.
- app_d row 42 cites "`stateful` effect (20.2, 15.1)" for ISR reentrancy; it is consistent with 15.1 and was left alone (out of scope).
