Status: current; red until TB4 / QZ-1 (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 CU-B7 rule 3, decision N14-L627: the current is also bounded by the feeding source's capability `i_cap`; below `i_all_fire` is `under_fire`, note `source_limit`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
port `i: 0A..=0.7A`, `i_all_fire` 800 mA, `v_oc.lo / R.hi` 833 mA
```

Expected: refused `C53816 one_shot_unsafe` (`under_fire`, note `source_limit`): source capability 0.7 A below 800 mA.
