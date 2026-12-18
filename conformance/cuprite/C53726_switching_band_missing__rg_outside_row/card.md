Status: current; red until TB3 (A10) (stub: the corpus runner runs CHECKED codes only)

Rule: Decision N14-L624: a switching row's `at` conditions bound its validity; a gate resistor outside the row is `R25901` note `switching_condition`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
FET switching row at rg 10 ohm; board gate resistor 33 ohm
```

Expected: refused (note `switching_condition`; `R25901` where the row is read).
