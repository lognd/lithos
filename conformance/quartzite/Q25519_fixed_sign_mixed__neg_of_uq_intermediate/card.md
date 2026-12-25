### Q25519 fixed_sign_mixed
Status: current. Pending: written before the check is built (decision N14-L772, N14-L773); the refuse/ source stays red until the checker emits this code.

Rule: an intermediate keeps the sign origin of its leaves: `a + b` of two unsigned fixed is unsigned-origin, so its unary minus is `Q25519 fixed_sign_mixed`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u8, frac: 4>, b: fixed<u8, frac: 4>) -> fixed<i16, frac: 4> { -(a + b) }
```
Expected: `Q25519 fixed_sign_mixed` at `src/main.qz:1:77`.

Fix (`accept/`): cross to signed fixed with `.to(fixed<i16, frac: 4>)` before negating.
