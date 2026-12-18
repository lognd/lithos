# report `fsm_others_gray_non_pow2`

Status: stub (no `expect_report.txt` yet, 11.11); tier 0.

- Rule: A code of the state register that names no state of the `enum` lowers to the reset state under every encoding; the FSM table prints `others -> <reset state>` whenever such a code exists and `others: none` when none does, and the report prints the width of the added comparison; no opt-out in v0 or v0.5 (6.3, decision N14-L700).
- Source sketch (not yet `src/main.gln`: the grammar gate refuses `enum Ph gray { .. }` with `R10201 syntax_unexpected`, unexpected `gray`, because the shared grammar registers no encoding word after `enum`; 6.3 spells it so; the file is added once the grammar takes it):
```text
enum Ph gray { .idle, .a, .b, .c, .d }
module ph(go: bool, q: out bool) on sys {
    state s: Ph = .idle;
    match s { .idle => { if go { s = .a; } }, .a => { s = .b; }, .b => { s = .c; }, .c => { s = .d; }, .d => { s = .idle; } }
    q = s != .idle;
}
```
- Expected: the table of `ph.s` prints `5 states, encoding gray u3, reset .idle` and the row `others -> .idle` (three gray codes name no state).
