Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.5 Other rows, decision N14-L624: a `qg` read outside its stated `at: { vgs, vds }` is `C53726` note `qg_conditions`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
FET facet: `qg` at vgs 10 V; driver `gate_drive_v` 12 V
```

Expected: refused `C53726 switching_facts_missing`, note `qg_conditions`.
