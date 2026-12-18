# Galena follow-ups: what is backed and what is not (2026-12-18)

Status: draft

<!-- frob:defer DOC007 because="a spec-review note, linked from no root page until the decision row lands" ticket=01MA3P99XGA8GTZRFG53TSRA41 -->

## off_check_unproved: no case, by spec

`G70301 safe_off_unproved` with cause `off_check_unproved` fires when the off-proof is
`unproved: <reason>` for a reason other than `bound_k` (galena 6.13, GA-62). Its reasons are a
checker's `timeout` or a missing engine, so no source-only conformance case can reach it.
`conformance/galena/DEFECTS.md` lists it as an uncased word until a checker exists, and
`docs/spec_review/D30_galena_decisions.md` records the same ruling. There is also no galena
crate yet (14.1 lists none under `crates/`), so there is no off-check path to unit-test.

Not implemented, on purpose: a stub case would assert nothing. The sibling cause
`off_check_refuted` already has a stub card (`G70301_safe_off_unproved__off_check_refuted`,
needs the off-proof checker). Open when the checker lands: add `__off_check_unproved` with a
`reason = "timeout"` witness, one case per reason the checker prints (spec gap: the closed set
of reasons is not listed in 6.10).

## SatFace error reversal: backed, implemented

Backed by lithos 4.12 step 7 (N14-L445: the hold) and the cost note (N14-L496: an error that
reverses while both bools are set is not seen by `i` until the flag drops); the suggested vector
is in `docs/notes/DECIDER_O3_N4_N8_PID.md`. The interp model `pid_step` in
`crates/quartzite/quartzite-mid/src/body/model.rs` still ran the pre-N14-L445 law (back-calculation
against the port's applied bound). It now applies the hold and uses `u - u_raw`, as 4.12 steps 6
and 7 state. Vectors: `crates/quartzite/quartzite-mid/tests/helpers.rs`
(`error_reversal_with_both_flags_set_keeps_the_integrator_frozen` and neighbours).

Spec wording gap, not edited here (DECISIONS.md and 4.12 are held by other tickets): 4.12 says the
integrator is "frozen in each direction while the port reports a clamp in it", but with only one
flag set an error that reverses is not held (step 7 zeroes `di` only in the clamped direction).
The "reverses while both bools are set" case is the only one that is frozen both ways. A reader
may take the note to cover the single-flag case; one clause in 4.12 would settle it.
