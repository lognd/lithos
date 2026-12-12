### Q10326 spelling_tf_at_sample_rate
Status: current

Rule: tf<z @ fs> (fix-it tf<z, ts>) (quartzite 2.6, 34). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
type Lp = tf<z @ 1kHz>;
```
Expected: `Q10326 spelling_tf_at_sample_rate` at `src/main.qz:1:16`.

Fix (`accept/`): write the sample interval, `tf<z, ts: 1/1kHz>` (the fix-it of 2.6; see D8 on its kind).
