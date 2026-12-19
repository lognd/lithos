### Q25304 int_runtime_slash
Status: current

Rule: bare `/` by a non-constant divisor on an integer, sq, uq or legacy fixed dividend (quartzite 3.2); a dec or pct dividend is `Q25517 pct_form_not_built`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn third(a: u16) -> u16 { a / 3 }
```
Expected: `Q25304 int_runtime_slash` at `src/main.qz:1:29`.

Fix (`accept/`): choose a division word, `/_`.
