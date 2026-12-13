### Q10318 spelling_inferred_set_lone_bang
Status: current

Rule: lone trailing `!` instead of `!auto` (quartzite 2.6, 15.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
error ReadError = Timeout;
fn read(raw: u8) -> u8! { if raw == 0 { return error.Timeout; } raw }
```
Expected: `Q10318 spelling_inferred_set_lone_bang` at `src/main.qz:2:23`.

Fix (`accept/`): write the inferred set `!auto`.

Corrected by ticket ~C2NSS8F: the source wrote `u8 ! {` (a space before the `!`), which `tools/grammar` refuses as `R10201 syntax_unexpected`; the step-6 row of Q10318 selects a `!` that ends a type, written `u8!`.
