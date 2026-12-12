### Q20315 spelling_ohm_rkm_code
Status: current

Rule: RKM code with a radix letter (4k7, 2R2) in .qz (quartzite 2.3, 2.6). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const r_pull = 4k7;
```
Expected: `Q20315 spelling_ohm_rkm_code` at `src/main.qz:1:16`.

Fix (`accept/`): write `4.7kohm`.
