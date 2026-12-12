### Q25103 const_not_integer
Status: current

Rule: const is not an integer (quartzite 2.3, 3.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const z_steps: u16 = 200*8/3;
```
Expected: `Q25103 const_not_integer` at `src/main.qz:1:22`.

Fix (`accept/`): write `.to(u16, .round)` (B2.5 card).
