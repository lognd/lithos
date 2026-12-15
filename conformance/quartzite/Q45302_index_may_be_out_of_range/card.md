### Q45302 index_may_be_out_of_range
Status: stub

Rule: an index not proved inside `0..N` (quartzite 14.0, D21, N14-Q300). A constant index selects its element with no run-time check; outside `0..N` it is this code. Ruling D21.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn second(v: [2]V<fixed<i16, 11>>) -> V<fixed<i16, 11>> { return v[2]; }
```
Expected: `Q45302 index_may_be_out_of_range` at `src/main.qz:1:68`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn second(v: [2]V<fixed<i16, 11>>) -> V<fixed<i16, 11>> { return v[1]; }
```

Stage 4 (the value-proof family of `Q45301 divisor_may_be_zero`).

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
