### Q25712 vec_row_literal_order
Status: current

Rule: row literal names out of the target type's order (quartzite 40.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
type PendX = vec<f32, 2, units: [theta: rad, omega: rad/s]>;
fn rest() -> PendX { [omega: 0[rad/s], theta: 0rad] }
```
Expected: `Q25712 vec_row_literal_order` at `src/main.qz:2:22`.

Fix (`accept/`): write the rows in the type's order.
