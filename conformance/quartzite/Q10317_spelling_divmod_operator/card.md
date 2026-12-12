### Q10317 spelling_divmod_operator
Status: current

Rule: `a /% b` instead of a.divmod(b) (quartzite 2.6, 3.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn tens(a: u8) -> u8 { let (q, _) = a /% 10; q }
```
Expected: `Q10317 spelling_divmod_operator` at `src/main.qz:1:39`.

Fix (`accept/`): write `a.divmod(10)`.
