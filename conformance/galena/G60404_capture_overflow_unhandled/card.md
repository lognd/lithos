# A10. `G60404 capture_overflow_unhandled`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A10. `G60404 capture_overflow_unhandled``.

- Bug class: An edge-capture module whose overflow event is left unread.
- Evidence: (no mined commit; rule from 6.11.1.9).
- Naive galena (`refuse/src/main.gln`):
```galena
module hall_cap(hall: bool at async(hall), edges: out ts_edge<step_dom>) on step_dom {
    inst cap = std.capture#(res: cap_dom, k: 2)(hall);
    edges = cap.edges;                        // cap.overflow left unconnected
}
```
- Expected: `G60404 capture_overflow_unhandled`, layer galena stage 6 (edge capture), emitter `galena`, at `src/main.gln:2:16`.
- Correct galena (`accept/src/main.gln`):
```galena
module hall_cap(hall: bool at async(hall), edges: out ts_edge<step_dom>, ovf: out event<step_dom>) on step_dom {
    inst cap = std.capture#(res: cap_dom, k: 2)(hall);
    edges = cap.edges;
    ovf = cap.overflow;                       // counted by the consumer, visible to firmware
}
```
- Why better: More than `k` edges in a step is a real event on a noisy hall line; it must be counted, never dropped silently.
