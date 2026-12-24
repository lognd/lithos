# report `fsm_forced_illegal_code_goes_reset`

Status: stub (no `expect_report.txt` yet, 11.11); tier 0. Open: galena has no test form that forces a state register to a code (6.9 fault kinds are `reset_skew`, `metastable`, `glitch`); the case stays a stub until one is specified, and this card is the record of that gap.

- Rule: A code of the state register that names no state of the `enum` lowers to the reset state under every encoding; the FSM table prints `others -> <reset state>` whenever such a code exists and `others: none` when none does, and the report prints the width of the added comparison; no opt-out in v0 or v0.5 (6.3, decision N14-L700).
- Source: `src/main.gln`.
- Expected: with the state register of `ph.s` forced to code 7 (no state) at one edge, the next cycle reads `.idle`.
