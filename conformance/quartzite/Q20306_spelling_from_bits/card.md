### Q20306 spelling_from_bits
Status: current

Rule: from_bits(raw, .check) (quartzite 2.6, 4.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
layout Ctrl: u8 { mode: u2, en: bool, _: u5 }
fn ctrl_of(raw: u8) -> Ctrl!auto { try from_bits(raw, .check) }
```
Expected: `Q20306 spelling_from_bits` at `src/main.qz:2:40`.

Fix (`accept/`): write `raw.to(Ctrl, .check)`.
