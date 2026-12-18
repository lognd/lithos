# Galena follow-ups: what is backed and what is not (2026-12-18)

Status: draft

<!-- frob:defer DOC007 because="a spec-review note, linked from no root page until the decision row lands" ticket=01MA3P99XGA8GTZRFG53TSRA41 -->

## off_check_unproved: reachable (corrected by ticket 9XJ9CYN, N14-L611, N14-L612)

`off_check_unproved` is reachable. The closed reasons are those of lithos 2.4.3 and 4.11
(`timeout`, `bounded(n)`, `bound_k`, `vacuous`, `bmc_unavailable`, `uninitialized_read`,
`missing_fairness` and the cross-product ones); the 6.10 "other than `bound_k`" exclusion is
removed (N14-L611), so `bound_k` is a cause of the word too. Cases of the word are writable now
from the source-reachable reasons: `bmc_unavailable` (engine lock without BMC); `timeout` where a
policy key bounds the engine (name the key before writing; `solver_steps` of 6.2 is for the
`match` solver, not the BMC, UNVERIFIED for the BMC); the rest through the fixture proving stage
of lithos 11.11 where it can inject an outcome. `uninitialized_read` is source-reachable only if
the off-proof's cone holds a memory; not claimed.

Cased as a stub: `conformance/galena/G70301_safe_off_unproved__off_check_unproved/` (card names the
reasons). The sibling cause `off_check_refuted` is the full base case `G70301_safe_off_unproved`.
There is still no galena crate (14.1 lists none under `crates/`), so there is no off-check path to
unit-test.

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
