# Appendix F. Design decisions and alternatives

Up: [08 Appendices](../README.md). Prev: [Appendix E](../app_e_assumptions_and_their_disposition.md). Next: [F.5 Kernel capability and the memory model](01_f_5_kernel_capability_and_the_memory_model_secti.md).

Each entry states the rule the specification adopts and the alternative that was weighed, with what reversing the choice would cost. Every entry is decided; none of the alternatives is specified. They are listed so that an implementer who meets the rule knows why it is shaped that way and what would have to change to reverse it. Codes and sections are those of this specification; family-wide decisions are in [DECISIONS.md](../../../DECISIONS.md), and every former question of this specification is a decided rule in the decision index of [section 33](../../05_build_policy_and_semantics/s33_decision_index.md).

## F.1 Syntax and types

- **Flat outcomes.** `?T` and `?T!E` are one flat outcome, and a chain carries one outcome with none as one more case (15.3, 23.1). No set-member none; no `?>` mark. Alternative: keep `?>` as an exact none-only mark.
- **Tight `T!E`.** The outcome type is written without spaces. Alternative: a spaced `T ! E`.
- **None is never inferred.** Alternative: let `-> U !` infer none as well and print it.
- **A written set at a boundary.** An inferred error set must be written where it crosses a boundary (`Q25811 error_set_inferred_at_boundary`). Alternative: a lock comment maintained by `lithos fmt`.
- **`&?T!E` and `[N]?T!E`** read as `(&(?T))!E` and `([N](?T))!E`. Alternative: refuse them with fix-its `(&?T)!E` and `&(?T!E)`.
- **Payload owner.** An error member's payload is declared once, in the module that declares it; a boundary's tag order is lexical. Alternatives: a program-wide namespace with agreement by type equality; the declaration order of the written set; a payload required in every set that names the member.
- **A resolving name is a mention.** Alternative: a new declaration shadows the import.
- **A declaration is a member position.** The member is renamed where it would collide. Alternative: one sentence in 2.1 saying so.
- **`5K` is not a delta.** Alternative: keep `K` as a delta in delta slots only.
- **No `wrap` store mode.** Wrapping is `wrapping uN`. Alternative: keep `u16 wrap` and define it as `wrapping u16`.
- **No `.round_half_up`.** Alternative: define it as ties toward positive.
- **Netlist slots take `4.7k` only.** Alternative: accept RKM codes in slots.
- **A compound's temperature factor is spelled `degC`.** Alternative: `K`.
- **Compiler output groups digits.** Alternative: ungrouped output, for greppability.
- **Net names keep schematic case.** Alternative: snake_case nets under the lint.
- **`converges never` is no clause.** Alternative: a written clause word, `converges unproven`.
- **`static` keeps its plain-bit placement restriction.** Alternative: a general top-level mutable `static`.
- **`count(c)` saturates, and its counter declares `sat`** (`Q34710 on_error_count_store_mode_missing`). Alternative: an unspecified mode read as `sat` for every writer, an inferred store mode, which rule 17 of section 0 forbids (F.6).
- **`spawn` is systems-profile only.** Alternative: firmware pools with the same row rules.
- **Covered parts are the profile's declared parts.** Alternative: a target set declared per project and per library manifest.
- **Rounding fix-its are suggestions only.** The rounding rows of the canonical-spelling table print the `.round` fix-it and `lithos fmt` never applies it, since a negative tie changes. Alternative: apply it when the value is provably non-negative.
- **An over-wide `!>` is an error** (`Q25804 chain_error_mark_adds_nothing`), not a lint. Alternative: a lint on a mark that adds nothing.
- **The naming lint is at `error` level** in `std.policy` (`policy.lint.naming`). Alternative: a lower std level that a project may keep.
- **The `std.publish` fix-it leaves the budget for the author** (12.5): a fix-it never inserts a number, so the build fails until a budget is written. Alternative: an example budget of 50 us (one conversion start, a lock and a store on an AVR-class core), rejected because a fix-it would then write a number nobody chose.

## F.2 Timing and liveness

- **C1 is total by construction** (21.1): an untimed wait is accepted only when its waker is in the closed class. Alternative: a dependence analysis, which accepts fewer refusals of live programs (4.8 fewer per hundred in the model) but admits programs that block (96 of 20,000 accepted programs in the model).
- **A free-running source's handler may keep its wake action behind the source's own hardware outcomes** (`on_rx`'s `orelse return`); a started source's handler acts on every exit. Alternative: require the action on every path (section 1's `console` would need `within`).
- **The token ring stays in the closed class.** Alternative: refuse request/response without `within`.
- **A count one hop from a rate-enforced source needs the one waiver.** Alternative: no check, with the dropped edges listed in 39.4.
- **An explicit `panic` or `unreachable` before a wake action disqualifies it;** an implicit panic site is reported, not excluded.
- **Rate enforcement is by masking** (the edges under the mask are dropped, 20.1). Alternative: a waiver-only written rate.
- **A rate-enforced deadline is measured from the enforced release,** and the hold-back is printed as a latency. Alternative: a deadline from the signal of up to `T_i + d`.
- **Polling background wakers and stoppable wakers are refused;** the fix-it is a trip bound, `within d` or a waiver. Alternative: keep them in the class and list them in 39.4.
- **A trip bound is required for every loop in a waker's release;** a software polling loop is an untimed wait; a starter's start error must fault. Alternatives: list the hardware poll before the action, the software loop, or a dead peripheral in 39.4 as environment.
- **The timeout-retry loop is closed** (about 1.9 points more refused-live programs in the model). Alternative: accept it and add to 39.4 "a background loop whose only exit is a timed wait's success, on an object with no closed-class waker, runs for ever", with a report line.
- **The waiter's own cancel is exempt from the stoppable-waker check.** Alternative: refuse it and list the idiom in the fix-it.
- **A start token's effect is read by value.** Alternative: a value-blind reading that exempts the start token by name, which refuses reconfiguration functions.
- **One code per stopping mechanism, loop kind and error-path kind** for the waker-stop family (`Q34224 wait_start_error_path_reaches_wait`, `Q34225 wait_waker_loop_polls_software`, `Q34226 wait_waker_stopped_by_escalation` and their siblings). Alternative: one code each.
- **Bounded buffers stay refused with a fix-it.** Alternative: an `N`-token queue ring (a new ring rule and a model).
- **Background tasks are FIFO, run to suspension, with no progress claim** (20.1). Alternative: a `background yield_every n` round-robin opt-in, not taken (decision [33.76](../../05_build_policy_and_semantics/s33_decision_index.md)). Likewise the entry state is required at every exit (19.1); alternative: per-outcome exit states in signatures.
- **The deferred release's `arm_at` is lowered** (the grid is kept, `k` samples are skipped, 12.3). Alternatives: re-phase the grid to `t_d` (no skip, phase lost), or lower every `arm_at` in startup and restart modes.
- **A deferred release with `D < R + L` is refused.** Alternative: time its response from the deferral instant.
- **The deferral term is the larger of the two.** Alternative: their sum (looser, safe).
- **`L` is `n` times the longest settle under `restart(max: n ..)`.** Alternative: an exact union bound from the restart's backoff.
- **A counting handler needs a waiver** (21.1). Alternative: the mask counts edges in a generated counter. A window stated as a waiver; alternative: refuse any listed `on e` task without a derived maximum.
- **The terminal trap after a hardware-assumed `noreturn` halts** whatever the panic policy says, and is counted in `premise_sites` (decision N14-Q175). Alternatives: route it to the panic policy unless that is the failed reset; exempt it and count it in the `noreturn` ledger only. `noreturn assumed` is an A1 fact off the waiver list (39.1); alternative: a counted waiver.
- **The uncertified `converges` contract is counted as a waiver automatically.** Alternative: a written `assumed(because:)` on it.

## F.3 Diagnostic codes

- **Edge/level mismatch** is a pair of facts of the netlist and the part profile, so both directions are stage 0 (`Q03307 arrow_edge_on_level_source`, `Q03308 arrow_level_on_edge_source`). Alternative: the second at stage 3 with a reworded definition.
- **Spelling forms the parser recognizes without names or types** (top-level `var`, top-level `state`, `reg.modify with { }`) are stage 1 (`Q10341 spelling_top_level_var`, `Q10342 spelling_top_level_state`, `Q10343 spelling_modify_with_sugar`); the immutable `static` (`Q20303 spelling_static_immutable`) stays stage 2. A split path takes the stage of its own check.
- **`Q25304 int_runtime_slash` and `Q25305 duration_runtime_slash`** are separate codes because their fix-its differ (integer division words against `.to(Ticks<..>, .ceil)` for a duration). Alternative: one code with a shared fix-it.
- **`Q34122 fnptr_called_outside_inside_list` is a code of its own** for a call through a function-pointer type from a context class outside its inside list. Alternative: reuse an existing code number.
- **`R25220 pi_powers_inexact` is `MAGNITUDE_NOT_EXACT`** and covers every magnitude outside a rational times pi^k in a proof position, not sums only. Alternative: keep the narrower sum-only slug and add a second code.
- **New codes only for new failure paths;** an extension of an existing path keeps its code.

## F.4 Derived linearization (section 40)

- **Exact-only first.** Derived linearization differentiates over exact rationals from v0.5; the enclosed path is v1 (0.5). Alternative: the enclosed path in the same tier as the exact path (priced at about 11 dev-weeks, pessimistic), with the `Q20001 tier_type_feature_not_in_tier` sentence of 40.0 deleted.
- **A section of its own,** not a part of 34. Alternative: move the text under 34 and renumber the cross-references.
- **The residual mode word is `.bisect`,** to avoid a second meaning of `.check` (the range word of `to(T, .check)`, 2.4). Alternative: `.check`, added to the kept homonyms of 2.6.
- **Models work in the unit `N*m/rad` for torque,** and 7.1's torque kind is unchanged (40.8). Alternative: torque `N*m` with inertia `kg*m^2/rad` and a `/1rad` in the gravity moment.
- **`policy.control.plant_must_be_derived` is `true` in `std.policy`** from the tier that ships section 40 (v0.5), with `control.residual_splits: 64`. Alternative: std `false`, which removes `Q26309 model_hand_plant_unlinked` from a default build.
- **A `model_fidelity` waiver is required for every certificate on a derived plant** (`Q26312 model_fidelity_waiver_missing`) until `conform` ships (v1). Alternative: a report line, which drops the sign-flip catch.
- **Waivers use the form `assume(kind, ..)`:** `assume(model_fidelity, ..)`, `assume(discontinuous, ..)`.
- **X2 fails the build**; `Q26307 model_closed_loop_gap` is registered with section 40 and emitted from v1, the tier of X2 (0.5); the AD/FD disagreement of X1 is an internal compiler error, not a code. Alternative: X2 as a report line, which lets a closed-loop gap over its bound ship.
- **One code per refusal path,** family 63 at stage 2 (the evaluator runs at const evaluation).
- **Rule R:** every construct of section 40 parses and types in v0 and is refused by the tier gate (`Q20001 tier_type_feature_not_in_tier`) until v0.5; the v1 constructs of 40.0 are refused the same way until v1. Alternative: no grammar for the gated constructs until their tier, which makes a later tier change the parse of existing programs.
- **regolith is a hard, deterministic, untrusted-producer dependency** (36.1, 40.9), pinned to tagged releases, with its version in the report.

