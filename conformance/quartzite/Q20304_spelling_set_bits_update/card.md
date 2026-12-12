### Q20304 spelling_set_bits_update
Status: current

Rule: layout field update x.set_bits(k: v) (quartzite 2.6, 15.4). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
layout Ctrl: u8 { mode: u2, en: bool, _: u5 }
fn arm(c: Ctrl) -> Ctrl { c.set_bits(en: true) }
```
Expected: `Q20304 spelling_set_bits_update` at `src/main.qz:2:29`.

Fix (`accept/`): write the record update `c with { en: true }`.
