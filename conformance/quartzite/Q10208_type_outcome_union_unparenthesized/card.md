### Q10208 type_outcome_union_unparenthesized
Status: current

Rule: `T!A | B` unparenthesized in a type (fix-it T!(A | B)) (quartzite 2.0, 23.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
error LinkError = Timeout | Crc;
fn read(raw: u8) -> u8!Timeout | Crc { if raw == 0 { return error.Timeout; } if raw == 0xFF { return error.Crc; } raw }
```
Expected: `Q10208 type_outcome_union_unparenthesized` at `src/main.qz:2:21`.

Fix (`accept/`): parenthesize the set, `u8!(Timeout | Crc)`.
