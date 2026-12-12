### Q20308 spelling_ohm_r_alias
Status: current

Rule: R alias of ohm in .qz (220R) (quartzite 2.3, 2.6). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const r_pull = 220R;
```
Expected: `Q20308 spelling_ohm_r_alias` at `src/main.qz:1:16`.

Fix (`accept/`): write `220ohm`.
