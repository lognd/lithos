### Q25710 vec_row_literal_name_unknown
Status: current

Rule: row literal names an entry the target type lacks (quartzite 40.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
type PendX = vec<f32, 2, units: [theta: rad, omega: rad/s]>;
fn rest() -> PendX { [theta: 0rad, omegaa: 0[rad/s]] }
```
Expected: `Q25710 vec_row_literal_name_unknown` at `src/main.qz:2:36`.

Fix (`accept/`): name the entry `omega`.
