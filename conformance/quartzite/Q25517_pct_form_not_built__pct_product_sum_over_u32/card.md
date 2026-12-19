### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L664, N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: `P16 * P16` is `[0..=4_294_836_225]` at `10^-8` and fits `u32`; `P16 * P16 + P16 * P16` is `[0..=8_589_672_450]` and does not (W2b): `Q25517 pct_form_not_built` at the sum. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: pct<u16>, b: pct<u16>, c: pct<u16>, d: pct<u16>) -> pct<u16> {
    let s = a * b + c * d;
    s.to(pct<u16>, .round, .sat)
}
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:2:13`.

Fix (`accept/`): round each product to `pct<u16>` first, or keep one product per intermediate.
