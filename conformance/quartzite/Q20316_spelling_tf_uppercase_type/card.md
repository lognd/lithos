### Q20316 spelling_tf_uppercase_type
Status: current

Rule: Tf<..> where Tf resolves to no user type; needs name resolution, stage 2 (quartzite 2.6, 34). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
type Lp = Tf<z, ts: 1/1kHz>;
```
Expected: `Q20316 spelling_tf_uppercase_type` at `src/main.qz:1:11`.

Fix (`accept/`): write `tf<..>`.
