### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L774); the refuse/ source stays red until the checker emits this code.

Rule: aligning `a` (32 integer bits) to `n = 40` needs 72 bits, over 64; the message omits the `.to` and says to narrow the finer operand with a rounding word, and the aligned operation is never suggested over 64 bits. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i32, frac: 0>, b: fixed<i64, frac: 40>) -> fixed<i64, frac: 40> { a + b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:81`.

Fix (`accept/`): narrow `b` to `n = 0` with a rounding word and a range word.
