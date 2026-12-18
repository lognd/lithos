Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.11, decision N14-L625: a part whose class the pack does not key and a pack with no `derating.current` default is `unproved: missing_fact derating.current(<part>)`.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
package lib.policy.fx_derate { derating.voltage = 0.9 }   // no current default
board b rev a { derating: lib.policy.fx_derate; .. }
```

Expected: accepted (no `C50601`); `unproved: missing_fact derating.current(<part>)`.
