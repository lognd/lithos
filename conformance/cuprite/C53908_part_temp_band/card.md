Status: current; red until TB1 (A9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.3 Thermal assumption, decision N14-L621: a `part_temp` limit is one-sided; a band has an unread end.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
require part_temp u1: 115degC..=125degC ref .junction source ".." proved_by fluorite:loop;
```

Expected: refused `C53908 part_temp_band`: band `115degC..=125degC` has an unread end. Fix: `<= 125degC`.

Fix: `require part_temp u1: <= 125degC ref .junction ..`
