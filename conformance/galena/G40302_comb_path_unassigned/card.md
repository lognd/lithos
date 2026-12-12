# A108. `G40302 comb_path_unassigned`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A108. `G40302 comb_path_unassigned``.

- Rule: a `wire` or `out` port is assigned on every path and before it is read (6.3). Refuse: `module t(go: bool, led: out bool) on sys { wire x: bool; x = not x; if go { led = x; } }` (two sites: `x` read before assignment; `led` unassigned when `go` is false). Accept: `state x: bool = false; x = not x; led = go and x;`.
