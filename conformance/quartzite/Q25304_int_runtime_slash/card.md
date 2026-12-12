### Q25304 int_runtime_slash
Status: current

Rule: runtime / on integers (quartzite 3.2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn third(a: u16) -> u16 { a / 3 }
```
Expected: `Q25304 int_runtime_slash` at `src/main.qz:1:29`.

Fix (`accept/`): choose a division word, `/_`.
