### Q10344 spelling_tf_fs_parameter
Status: current

Rule: `tf<z, fs>` instead of `tf<z, ts>` (quartzite 2.6, 34.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
type Lp = tf<z, fs: 1kHz>;
```
Expected: `Q10344 spelling_tf_fs_parameter` at `src/main.qz:1:17`.

Fix (`accept/`): write the sample interval, `ts: 1/1kHz` (the fix-it of 34.1; see D8).
