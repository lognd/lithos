### Q25305 duration_runtime_slash
Status: current

Rule: runtime / of a duration by a tick period or duration (quartzite 3.1, 13.2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn steps(t: ms<u32>) -> u32 { t / 1ms }
```
Expected: `Q25305 duration_runtime_slash` at `src/main.qz:1:33`.

Fix (`accept/`): choose a division word (or `.to(Ticks<..>, .ceil)` for a tick count).
