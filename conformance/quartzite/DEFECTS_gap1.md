# Quartzite corpus gap 1: spec problems

Status: current

Found while writing the cases of the first third of the quartzite codes that had none (sorted ascending,
`Q00001 tier_profile_feature_not_in_tier` .. `Q25804 chain_error_mark_adds_nothing`; ticket ~NNB7KZH). Each
stub's `card.md` names the item below that blocks it. Nothing here has been run: no quartzite compiler exists.
The spec is the authority; these are proposals for a spec decision row, not edits.

| # | Problem | Codes blocked (stub) or at risk (full) |
|---|---|---|
| D1 | The CARDS.md prelude always writes the G.1 `runtime { .. }` block and `unused pins: input pull_down;`. It has omit rules for its `policy` line and `supervise` root, none for these two, so a case whose refusing line is a `runtime` entry or a missing `unused pins` policy refuses with a duplicate block instead. Proposal: omit the prelude `runtime` block (and `unused pins` line) when `main.qz` writes one. | Q10003, Q10307, Q10322, Q10336, Q07104, Q02101 |
| D2 | A case workspace has no fact-file slot: CARDS.md Case layout and lithos 11.11 list `src/`, `carries/`, `store/`, `lithos.lock`, never a `.qzp`, `.qzf` or `.qzpatch`, and the esc_a part facts (stm32g474, drv8323rs) are not printed. Every stage-0 code whose predicate is over a profile fact cannot be raised. Proposal: a `refuse/profile/` slot holding a `.qzpatch` (with `because:`) over the fixture part, or a printed minimal part fixture. | Q00001, Q01201..Q01203, Q04201, Q07001, Q07002, Q07004..Q07007, Q07105..Q07122, Q07124, Q07125, Q07214, Q10330, Q25501 |
| D3 | The esc_a fixture (cuprite 7.19 excerpt) has no USART, I2C, SPI (the drv8323rs SPI nets are "not in this excerpt"), CAN, GPIO input, push-pull GPIO output, level-output part, RTC or switch, and its `test_access` is not printed. The CARDS.md board variants add only `tim2`. Proposal: print the fixture's added nets, or add a board variant with one bus of each kind and a button. | Q03301..Q03305, Q03307..Q03310, Q03501, Q03504, Q03505, Q03511..Q03519, Q03526, Q03528, Q06101..Q06103, Q06105, Q06106, Q06108..Q06110, Q07008, Q07101..Q07103, Q07114, Q07203, Q07206..Q07211, Q10333, Q10335, Q10343, Q18210, Q23501, Q25212, Q25213, Q25608, Q25609 |
| D4 | 27.6 defines `derived` calls, carries, producers and the accepted build report but prints no minimal `.lart` body, no named producer outside `std.control` and root finding, and no accepted-report fixture, so the carry codes have no refusing workspace. | Q00807, Q00808, Q00809, Q00811, Q00812 |
| D5 | No section prints a complete minimal `--release` workspace (`variant release { .. }`, the debug policy of 26, the ladder sign-off of 27.2 and 28), so the other release-gate codes an otherwise empty program raises under `check --release` are unknown, and a test cannot be told to run as the release variant. | Q08101, Q08102, Q08103, Q08105, Q10002, Q18211 |
| D6 | `Q08104 lock_level_invalid` and `Q08105 lock_step_missing` are defined only by their code rows: section 26 has no `.locked(level: n)` and no `provision { lock: after bench }` grammar or example. | Q08104, Q08105 |
| D7 | Retired waiver spellings with no printed site: `assume_access(k, ..)` (what `k` ranges over and where the waiver is written) and `assume_timing` (no argument list or site). Their fix-its are stated, the refusing source is not. | Q10319, Q10331 |
| D8 | Transfer functions: `ts` is "a quantity of unit `s/Sa`" (34.1) while the fix-it of `Q10344 spelling_tf_fs_parameter` writes `ts: 1/fs`, which has unit `s` unless `Hz` is `Sa/s`; the cases follow the fix-it (`tf<z, ts: 1/1kHz>`). No const `tf` value (coefficients) is spelled anywhere a case can copy, so a `filter(H)` store cannot be written. | full at risk: Q10326, Q10344, Q20316; stub: Q25601, Q25602 |
| D9 | The retired `watchdog .. check_in [..]` block is named by its two keywords only (2.4, 21.4); its full refusing form is never printed. | Q10347 |
| D10 | `Q20001 tier_type_feature_not_in_tier` names "width, softfloat, units stub" but 0.5 and 31 name no type a v0 program can write that is outside v0. | Q20001 |
| D11 | Section 25 requires `migrate(from: n)` on a `compat backward` layout but never shows where it is written (layout body, a function, beside the layout). | Q22201 |
| D12 | Instant widths: 13 never spells a narrow `Instant` type, and the width of the prelude tick `Instant` is not fixed, so neither a narrow store nor a mission-horizon wrap can be written. | Q24801, Q25251 |
| D13 | `Q25003 store_trap_under_zero_panic_budget` needs `budget { panic_sites: 0 }`, which 23.2 says a program with a `budget_timer` cannot reach; the prelude runtime takes one, so `Q68201 panic_site_over_budget` rides along. The case allows it in both runs. | full at risk: Q25003 |
| D14 | 4.1 names `unsafe transmute` but never spells the call. | Q25007 |
| D15 | 14.3 refuses `rot2<electrical>` "where a mechanical angle is expected" but spells no mechanical-angle type or parameter. | Q25204 |
| D16 | On esc_a every ADC sensor is chain-bound (`from board.<chain>`), and `rails`, `noise`, `map`, `range` are chain facts whose restatement is `C53706 sense_fact_restated`; the sensor-clause codes therefore need a non-chain sensor board. | Q25303, Q25306, Q25603, Q25605, Q25606, Q25607, Q25611 |
| D17 | `Q25405 anytime_target_unreachable` says "within the budget" without saying which budget (the context budget or a written `within`). | Q25405 |
| D18 | No printed loop fixes a `rot3` source whose accumulated orthonormality error exceeds `rot3.err_bound: 8ulp`. | Q25701 |

Assumptions the full cases make, each also in the case's `card.md` note: `pb1` is covered by esc_a's
`unused mcu: analog;` line (Q03529); the stm32g474 ADC kernel clock is at most 60 MHz (Q06104) and its brown-out
levels are near 1.7 to 2.8 V (Q07009); the prelude supplies input ports `x_in: f32` and `t_motor: degC<i16>`
named by task parameters (Q25404, Q25604), as CARDS.md says it does for ports a task names.
