### Q25402 interval_compare_indeterminate
Status: current

Rule: indeterminate interval comparison (quartzite 11.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const ok = (1V..=3V) < 2V;
```
Expected: `Q25402 interval_compare_indeterminate` at `src/main.qz:1:22`.

Fix (`accept/`): compare one named end, `.hi`.
