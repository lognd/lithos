### Q25102 const_not_fit_destination
Status: current

Rule: const does not fit its destination (quartzite 3.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const n: u8 = 300;
```
Expected: `Q25102 const_not_fit_destination` at `src/main.qz:1:15`.

Fix (`accept/`): store into `u16`.
