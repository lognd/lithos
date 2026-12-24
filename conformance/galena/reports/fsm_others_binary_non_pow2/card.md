# report `fsm_others_binary_non_pow2`

Status: stub (no `expect_report.txt` yet, 11.11); tier 0.

- Rule: A code of the state register that names no state of the `enum` lowers to the reset state under every encoding; the FSM table prints `others -> <reset state>` whenever such a code exists and `others: none` when none does, and the report prints the width of the added comparison; no opt-out in v0 or v0.5 (6.3, decision N14-L700).
- Source: `src/main.gln`.
- Expected: the table of `ph.s` prints `5 states, encoding binary u3, reset .idle` and the row `others -> .idle` (codes 5, 6 and 7 name no state), and the width of the added comparison.
