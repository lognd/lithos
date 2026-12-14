### R10202 directive_unknown (quartzite attribute)
Status: current

Rule: an unknown attribute is the kernel directive code in every product (lithos 3.2, decision N14-L323; the retired quartzite code is `Q10401`). Layer: kernel stage 1.

Refusing source (`refuse/src/main.qz`):
```quartzite
#[hot]
fn ident(v: u8) -> u8 { v }
```
Expected: `R10202 directive_unknown` at `src/main.qz:1:3`.

Fix (`accept/`): delete the unknown attribute.
