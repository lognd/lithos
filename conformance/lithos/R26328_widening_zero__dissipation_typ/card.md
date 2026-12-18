Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 dissipation `basis`, decision N14-L622: a `.typ` dissipation band enters through the facet's `dissipation_margin_ratio` `r` as `band(0..=(1 + r) * value)`; with no ratio it is `R26328 widening_zero`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
dissipation: [{ drive: 0W..=2.5W, basis: .typ, .. }]   // no dissipation_margin_ratio
```

Expected: refused `R26328 widening_zero` on the dissipation term.
