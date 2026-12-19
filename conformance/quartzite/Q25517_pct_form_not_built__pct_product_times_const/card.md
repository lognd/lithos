### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: `P16 * P16` is `[0..=4_294_836_225]` at `10^-8` and fits `u32`; times 2 it is `[0..=8_589_672_450]` and does not (W2b), and a PCTI at `10^-8` has no operator class: `Q25517 pct_form_not_built`, never `R25101 intermediate_over_64` (33 bits). No `pct` source refuses with `R25101`: every pct interval is at most 33 bits, so W2b fires first. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(p: pct<u16>, q: pct<u16>) -> pct<u16> { (p * q) * 2 }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:46`.

Fix (`accept/`): round the product to `pct<u16>` with `.to` before the factor.
