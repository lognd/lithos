### Q20305 spelling_flag_has
Status: current

Rule: f.has(.a) on flags (quartzite 2.6, 6.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
flags Errs: u8 { ovr = 0, fe, ne }
fn overrun(e: Errs) -> bool { e.has(.ovr) }
```
Expected: `Q20305 spelling_flag_has` at `src/main.qz:2:33`.

Fix (`accept/`): write `.ovr in e`.
