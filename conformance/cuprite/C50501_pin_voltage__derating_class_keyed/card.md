Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: 7.11, decision N14-L625: the factor is read by part class; the pack-level scalar is the default for a class the pack does not key.

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
package lib.policy.fx_derate { derating.voltage = 0.9, derating.voltage.cap = 0.8 }; a 6.3 V capacitor on a 5 V rail
```

Expected: accepted: class `cap` factor 0.8 (5.04 V limit) applies, default 0.9 for other classes.
