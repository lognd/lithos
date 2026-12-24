### Q25715 element_type_not_first
Status: current

Rule: the type arguments are checked by resolution (quartzite 14.1, release 2 row R2-08): the first argument must resolve to a type, a unit counts as a type, and every later size must resolve to an integer constant. A declared integer `const` written first and a type written later is refused by the resolved reading, not by the spelling of the name. Layer: quartzite stage 2.

Refusing source (`refuse/src/main.qz`):
```quartzite
const ROWS: u8 = 3;
const COLS: u8 = 4;
fn pick(a: mat<ROWS, COLS, f32>) { }
```
Expected: `Q25715 element_type_not_first` at `src/main.qz:3:12`.

Fix (`accept/`): write the element type first.
