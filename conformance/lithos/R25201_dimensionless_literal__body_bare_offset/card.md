### R25201 dimensionless_literal
Status: stub

Rule: a bare literal added to a quantity in a `fn` body (quartzite 7.1, D17, N14-Q296). The kernel owns the code and quartzite prints it (7.2). Ruling D17.

Refusing source (`refuse/src/main.qz`):
```quartzite
fn off(v: V<fixed<i16, 11>>) -> V<fixed<i32, 11>> { v + 1 }
```
Expected: `R25201 dimensionless_literal` at `src/main.qz:1:57`.

Accepted source (`accept/src/main.qz`):
```quartzite
fn off(v: V<fixed<i16, 11>>) -> V<fixed<i32, 11>> { v + 1V }
```

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The task of its wave writes the pair and the value vectors; the decider's `at` is the line and column of the token named in the sketch.
