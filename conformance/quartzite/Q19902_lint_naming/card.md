### Q19902 lint_naming
Status: current

Rule: naming convention (quartzite 2.1, 2.6). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn ReadRaw(v: u8) -> u8 { v }
```
Expected: `Q19902 lint_naming` at `src/main.qz:1:4`.

Fix (`accept/`): name the function in snake_case.
