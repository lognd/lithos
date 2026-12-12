# A64. `G40201 unreachable_state`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A64. `G40201 unreachable_state``.

- Bug class: A state machine with a state no parameter value can reach (dead logic that hides a missing transition).
- Evidence: (no mined commit; rule from 6.3, State machines)
- Naive galena (`refuse/src/main.gln`):
```galena
enum Ph { .idle, .run, .dead }
module ph(go: bool, q: out bool) on sys {
    state s: Ph = .idle;
    match s { .idle => { if go { s = .run; } }, .run => { if not go { s = .idle; } }, .dead => { s = .idle; } }
    q = match s { .idle => false, .run => true, .dead => false };
}
```
- Expected: `G40201 unreachable_state`, layer galena stage 4 (reachability), emitter `galena`, at `src/main.gln:1:24`.
- Correct galena (`accept/src/main.gln`):
```galena
enum Ph { .idle, .run }
module ph(go: bool, q: out bool) on sys {
    state s: Ph = .idle;
    match s { .idle => { if go { s = .run; } }, .run => { if not go { s = .idle; } } }
    q = match s { .idle => false, .run => true };
}
```
- Why better: The extracted table lists every unreachable state; one that no parameter value reaches is an error, so a forgotten transition into it cannot hide as dead code.
