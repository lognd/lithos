# 32. Error codes -- stage 9

Status: current

**Stage 9.** Layer: stage 9, the binary verifier (protected windows, final response time, WCET, stack). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q92001 protected_window_missed` | protected-sequence window missed in the binary | error | 9 binary verifier | 18 | row |
| `Q92002 bundle_bit_operand_mismatch` | bundle bit operand disagrees with the profile field | error | 9 binary verifier | 18 | row |
| `Q94421 image_object_unprovenanced` | `<section or symbol>` comes from `<object or archive member>`, which this build did not compile and no 41.10a block names | error | 9 binary verifier | 27.4, 39.1 | row |
| `Q94501 rta_deadline_miss_final` | final RTA on computed WCET misses a deadline (non-measured posture) | error | 9 binary verifier | 21.3 | row |
| `Q94502 budget_wcet_exceeded` | body worst-case time exceeds its budget | error | 9 binary verifier | 20.1, 21.3 | row |
| `Q94503 region_bound_exceeds_budget` | `<region>`: `proved` bound `step_wcet` `<t>` exceeds budget `<b>` (a v0 straight-line region bound; decision N14-Q226) | report | 9 binary verifier | 21.3, 27.1 | row |
| `Q98001 stack_bound_exceeded` | stack bound exceeds the stack | error | 9 binary verifier | 24.3 | row |
| `Q98002 lowering_shape_missed` | `<construct>` at `<site>` lowered to `<k>` instructions, contract is `<j>` (toolchain `<hash>`) | error (generator), emitted from v0.5 | 9 binary verifier | 29.1 | row |
| `Q98003 fp_instruction_without_fpu` | an FP instruction in the linked code of a context without the `fpu` effect; not waivable (decision N14-L710) | error | 9 binary verifier | 24.3 | row |

Counts: each code appears once with its slug, in one stage table (stage 7, C emission, owns none). No count is printed here: the number of codes of a stage is the row count of its table, and CODES.md is the register of record. 3 are lints (`Q19901 lint_loop_bound_is_for`, `Q19902 lint_naming`, `Q29902 lint_error_absorb`); the codes defined and emitted from a later tier are exactly the rows whose Severity says `emitted from v0.5` or `emitted from v1` (`Q89001 mpu_region_count_exceeded` and `Q89002 mpu_region_misaligned` are v0, 24.3). A new code takes the next free number of its stage and family (CANON K30 rule 2); a retired number is never reused (00_intro_and_rules.md, Retired numbers).
