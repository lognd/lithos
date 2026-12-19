### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: a `.sat` on a `.to` whose source interval is already inside the target is accepted with no effect; without it a wider source is refused (N14-L791, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(raw: int<0..=8190>) -> uq<1, 15, 0..=1> { (raw / 4095).to(uq<1, 15, 0..=1>, .round) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:48`.

Fix (`accept/`): the accepting source has `raw: int<0..=4095>`, whose mantissa `0..=32768` is inside the target, so the written `.sat` is accepted and changes nothing.
