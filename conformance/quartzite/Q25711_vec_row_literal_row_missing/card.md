### Q25711 vec_row_literal_row_missing
Status: current

Rule: row literal omits an entry of the target type (quartzite 40.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
type PendX = vec<f32, 2, units: [theta: rad, omega: rad/s]>;
fn rest() -> PendX { [theta: 0rad] }
```
Expected: `Q25711 vec_row_literal_row_missing` at `src/main.qz:1:33`.

Fix (`accept/`): add the `omega` row.
