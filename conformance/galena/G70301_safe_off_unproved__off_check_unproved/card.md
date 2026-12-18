# G70301 `safe_off_unproved` (cause `off_check_unproved`)

Status: stub

Decision N14-L611 (ruling R8). The off-proof returned an outcome that is not `proved` and not a refutation: the safe-off claim of a `std.half_bridge` is unproved. In a check build and in a release build the outcome is an error, not waivable; a waiver does not downgrade it. Reasons (the closed list of 4.11): `bmc_unavailable` (the engine is missing), `bound_k` (the depth bound ends before the claim is decided), `vacuous` (the implication's antecedent is never true within the depth), `timeout` (the checker ran out of its budget). Fix: raise the depth bound or give a smaller cone for `bound_k`; strengthen the antecedent source for `vacuous`; install or pin the engine for `bmc_unavailable`.

Cases to write when the off-proof checker exists (each a refuse/accept pair; `at` is the `half_bridge` inst):

- `bmc_unavailable`: source-reachable; build with no engine pinned. Refuse: error, `witness = { cause = "off_check_unproved", reason = "bmc_unavailable" }`. Accept: the same design with the engine present and the off-proof `proved`.
- `bound_k`: a design whose `bound_k` is below the depth the proof needs. Refuse: reason `bound_k`. Accept: the bound raised.
- `vacuous`: an antecedent that never holds within the depth (the trip net is tied low). Refuse: reason `vacuous`. Accept: the antecedent reachable.
- `timeout`: the fixture proving stage of 11.11 injects the outcome: a `proofs` record with `proves = "galena:<module>.<inst>.off_check"` and `outcome = "unproved:timeout"` (decision N14-L644).

Stub (`status = "stub"`): no workspace, so the case is `uncased` and never a pass. Nothing was run: no galena compiler or off-proof checker exists yet.
