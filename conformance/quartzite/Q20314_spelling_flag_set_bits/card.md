### Q20314 spelling_flag_set_bits
Status: current

Rule: f.set_bits(..) on flags (quartzite 2.6, 6.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
flags Errs: u8 { ovr = 0, fe, ne }
fn add_two(e: Errs) -> Errs { e.set_bits(.ovr, .fe) }
```
Expected: `Q20314 spelling_flag_set_bits` at `src/main.qz:2:33`.

Fix (`accept/`): write the union `e | .ovr | .fe`.
