# 27.5 Policy (rule 17)

Status: current

Since 1.0: [18. What a build says: rows, waivers, the report, the release](../../1.0/18_rows_and_release.md) goes before this text.

Up: [27. Budgets, variants, waivers, policy, the build report](00_27_budgets_variants_waivers_policy_the_build_rep.md) -- Prev: [27.1-27.4](00_27_budgets_variants_waivers_policy_the_build_rep.md) -- Next: [27.6 Carries and locks](02_27_6_carries_and_locks.md)

The language's defaults fall into two bins, and only the first is free:

1. **Derived** from facts the program states: prescalers, sampling times, debounce counts, settle times, priorities, the realization order of a `filter`. These are inference, not defaults, and never need a policy. Where a fact admits several legal solutions (a prescaler, a PLL, a bit timing, a sampling time), the derivation is a search whose pack signature states its objective (`Q07214 decision_search_objective_missing`) and a total tie-break, so it has one answer; a search without both is a producer and its result is a carry (27.6).
2. **Opinions**: `rails` count, `rot3.err_bound`, `anytime.diverges_after`, whether a task deadline is its period, the filter realization, whether a watchdog is required, whether reset cause must be read, whether actuators need a `safe` state, whether float contraction and flush-to-zero are allowed. Each is a named entry in `policy { }`; a program names it once, or opts into `..std.policy` for the entries std holds, or the first site that needs it is `Q<stage>72nn <thing> unspecified and policy.<entry> is unset` (one code per entry, family 72; stage 0, 2 or 3 by where the entry is read; `Q17201 policy_level_retries_below_min` and `Q17202 policy_remask_bus_retries_below_min` are separate codes for the below-2 paths, not unset entries).

There is no third bin of lexical defaults: a representation the program did not write is never chosen for it. `Hz` does not mean `Hz<u32>`, a `rot3` has no default representation, and angles have no default encoding; each is written at the site (`R20102 unit_without_number`, `R20103 angle_untyped`, `R20104 rotation_representation_missing`; 7, 14).

```quartzite
policy {
    ..std.policy,                     // the 14 std entries, listed first below
    // std entries: each holds the pessimistic end of its range, is a build-failing limit, or is a lint level
    task.budget: explicit,  // std: explicit. Alternative: period, a relaxation (below)
    supervision.watchdog: required,
    startup.reset_cause: must_read,
    actuator.safe_state: required,
    input.bounce: required,  // a switch part declares bounce, or the policy names a bound
    control.plant_must_be_derived: true,  // 40.6: an ss feeding a certificate is linearized, linked by approximates:, or carries because:
    time.tick_tolerance: 0%,  // deadline vs tick resolution, Q34808 period_not_whole_ticks: only exact multiples are silent (13.1)
    fp.contract: off,  // CANON K19: no fused multiply-add contraction
    fp.ftz: off,  // CANON K19: no flush-to-zero
    control.residual_splits: 64,  // limit: 40.3 bisection of the trusted residual check
    const_eval.fuel: 10_000_000,  // limit: compile-time evaluation steps before Q26205 const_eval_fuel_exceeded
    lint.naming: error,  // 2.1's naming, with a rename fix-it
    lint.error_absorb: report,  // `_` over an error set or none; a member a set gained is Q29903 error_set_gained_member_absorbed by rule (23.1)
    lint.loop_bound_is_for: report,  // `loop bound n` with a counter is `for _ in 0..n` (2.6)
    // ceilings and ladder settings (27.4, 28): 0 or the stated default unless written; not opinions
    waivers: 0, dep_waivers: 0, retire_waivers: 0,  // CANON K10
    min_serials: 3,  // CANON K17; a release envelope may override it
    retire_age_report: 90d,  // CANON K10: lithos show --expiring reports retire rows older than this
    retests: 2,  // bench retests of one serial before T50211 retest_limit (28.2)
    // program values: std holds none; a site that needs one while it is unset is its 72nn code
    task.deadline: period,  // Q37209 decision_task_deadline_missing (20.1)
    startup.identity: check,  // Q07216 startup_identity_undecided (16.2); or unchecked assumed(..)
    adc.rails: 3,  // below a sensor's noise + 1 counts it is Q25606 sensor_rails_below_noise there (12.2); Q27201 decision_adc_rails_missing
    rot3.err_bound: 8ulp,  // Q27203 decision_rot3_err_bound_missing
    anytime.diverges_after: 3,  // Q27205 decision_anytime_diverges_after_missing
    filter.realization: sos,  // 34.3
    filter.rounding: trunc,  // 34.3: magnitude truncation, no granular limit cycles (34.4)
    int.compound_assign: trap,  // Q27202 decision_compound_assign_mode_missing; `trap` here is an operator-level choice (27.4)
    input.level_retries: 4,  // Q37212 decision_level_retries_missing: consecutive releases that clear no flag before `.level_stuck`; error-ended releases do not count; confirmed releases only, at least 2; a re-masking after a remask step neither counts nor resets, an acknowledgement still set at its read-back is not a clear
    input.remask_bus_retries: 24,  // Q37213 decision_remask_bus_retries_missing: consecutive bus-error re-enables of one condition member before `.level_stuck`; at least 2 (Q17202 policy_remask_bus_retries_below_min)
}
```

`adc.alias_margin` is a program value (12.2): the required margin `m` is written on the sensor (`alias_margin: m`) or once in the policy (`adc.alias_margin: 20dB`); the attenuation it is checked against is derived from the chain's `bw` and the trigger rate of the sensor's ADC claim (12; `C53706 sense_fact_restated` if firmware authors a chain fact); with neither written it is `Q07215 decision_adc_alias_margin_missing`.

The report counts sites per entry ("47 sensors used policy.adc.rails = 3"). A `policy { }` block that is empty is the strict mode: every opinion is written at its site. The one-line `..std.policy` is the ergonomic mode. There is no mode where an opinion applies and nobody wrote it anywhere.

**Lint levels** are `off | report | error`, one list for every `policy.lint.*` entry: `report` lists the sites in the report only, `error` refuses the build; there is no `warn` level, which would print a diagnostic that did not stop the build, against rule 8 and 27.1 (no warning channel), and a `warn` value is `Q10323 spelling_lint_level_warn` (fix-it `report`). Raising a lint or code level above its `std.policy` level is free; lowering it below the std level is a clause waiver, one `Waiver` record per code, written `lint.naming: off assumed(because: "..", expires: "..")` and counted against `waivers` (27.4); a code that is not waivable is always `error` and no policy line lowers it. Policy values are bare words (`trunc`, `explicit`, `fault`), never a dotted variant. The lints are `lint.naming` (std `error`), `lint.error_absorb` (std `report`) and `lint.loop_bound_is_for` (std `report`); there is no `lint.chain_mark`, since the marks are exact (15.3).

**No switch entries.** There is no policy entry whose only value is `required`, because an entry whose one alternative is "skip the check" is not an opinion (bin 2) but a switch that weakens G9, G11 and G12; the checks it would name, `supervision.restart_escalation` (23.3), `supervision.persistent_error` (20.1), `part.on_init_error` (12.3), `adc.bandwidth` (12.2) and `input.condition_remask` (22.3), are always on. Their site rules always apply, with the same `Q37204 decision_fault_restart_escalate_missing`, `Q37205 decision_error_restart_escalate_missing`, `Q37206 decision_on_init_error_missing`, `Q07202 decision_adc_bandwidth_missing`, `Q37207 decision_remask_missing` and `Q34708 consecutive_missing`; writing one of the keys is `Q10321 spelling_deleted_policy_entry` (delete the entry). Two more keys do not exist and are refused by the same code: `timing.overrun` (an exceeded measured budget is always a fault routed to `on .fault`, 20.4; logging it and running on is not offered) and `lint.decided_compare` (a decided comparison is `Q29901 lint_decided_compare`, an error waived per item). `supervision.watchdog`, `startup.reset_cause`, `actuator.safe_state` and `input.bounce` stay, since each has a real alternative.

**A relaxed std entry is a waiver.** Every std entry holds the pessimistic end of its range, so a program line that sets one to another value removes a check a guarantee rests on (`task.budget: period`, `actuator.safe_state: optional`, `control.plant_must_be_derived: false`, `time.tick_tolerance: 2%`, `fp.contract: on`). It is a clause waiver, written `actuator.safe_state: optional assumed(because: "..", expires: "..")`, counted and listed by slug (the entry name) and site with the others (27.4) and added to the assumptions of the guarantee line (39); without the suffix it is `Q17203 policy_loosened_without_waiver` (stage 1; the fix-it inserts `assumed(because: "", expires: "")`, which is itself refused until both are written). Relaxing `fp.contract` or `fp.ftz` also moves the A6 term of the release relation to `retire: twin` (backend `target(<mcu>)`, grade `estimated`; CANON K19). Not relaxations: a raised limit (`const_eval.fuel`, `control.residual_splits`), which only moves where the build fails; a ceiling or ladder setting (`waivers`, `min_serials`, `retests`), which the release record prints (an `envelope { min_serials: n }` below the policy value prints `min_serials: n (policy m)`, CANON K17); a raised lint level; and a program value, which has no std value to relax from and is a stated fact, printed with its site count and, where a guarantee cites it, beside the waivers (`policy cited: input.level_retries = 8`, 39).

The std policy has 14 entries: eleven that are strictly pessimistic or build-failing limits (`task.budget`, `supervision.watchdog`, `startup.reset_cause`, `actuator.safe_state`, `input.bounce`, `control.plant_must_be_derived`, `time.tick_tolerance`, `fp.contract`, `fp.ftz`, `control.residual_splits`, `const_eval.fuel`) and three lint levels. The ceilings and ladder settings are not std entries; each has the default stated above.
