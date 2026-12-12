### Q10401 attribute_unknown
Status: current

Rule: unknown attribute (quartzite 2.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
#[hot]
fn ident(v: u8) -> u8 { v }
```
Expected: `Q10401 attribute_unknown` at `src/main.qz:1:3`.

Fix (`accept/`): delete the unknown attribute.
