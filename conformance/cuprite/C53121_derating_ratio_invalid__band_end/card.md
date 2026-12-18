Status: current; red until TB5 (B9) (stub: the corpus runner runs CHECKED codes only)

Rule: Decision N14-L625: a Band factor's ends are each in (0, 1].

Board (src/board.cup, illustrative sketch; the owning ticket writes the case against the real board form):

```
package lib.policy.fx_derate_bad { derating.voltage = band(0.9..=1.2) }
```

Expected: refused `C53121 derating_ratio_invalid`: band end `1.2` outside (0, 1]. Fix: `band(0.9..=1.0)`.

Fix: `derating.voltage = band(0.9..=1.0)`
