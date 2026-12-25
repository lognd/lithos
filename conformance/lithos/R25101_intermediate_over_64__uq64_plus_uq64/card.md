### R25101 intermediate_over_64
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: `fixed<u64, frac: 0> + fixed<u64, frac: 0>` is `[0..=2^65-2]`, width 65: `R25101 intermediate_over_64`. `fixed<u32, frac: 0> * fixed<u32, frac: 0>` has width 64 and is accepted. Layer: kernel stage 2 (type spine).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u64, frac: 0>, b: fixed<u64, frac: 0>) -> fixed<u64, frac: 0> { a + b }
```
Expected: `R25101 intermediate_over_64` at `src/main.qz:1:79`.

Fix (`accept/`): narrow the operands to 32 bits (`fn f`, the sum fits) or multiply 32-bit operands (`fn g`, exactly 64 bits).
