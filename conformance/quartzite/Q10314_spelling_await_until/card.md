### Q10314 spelling_await_until
Status: current

Rule: `await_until(c)` instead of `await c` (quartzite 2.6, 21.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared ready: bool = false;
task waiter(r: shared bool) { await_until(r.read()); }
run waiter(ready) every 10ms budget 5us;
```
Expected: `Q10314 spelling_await_until` at `src/main.qz:2:31`.

Fix (`accept/`): write `await r.read();`.
