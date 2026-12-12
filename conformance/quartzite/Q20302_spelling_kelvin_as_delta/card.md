### Q20302 spelling_kelvin_as_delta
Status: current

Rule: K used as a temperature delta (quartzite 2.6, 7). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const t_amb = 25degC +/- 2K;
```
Expected: `Q20302 spelling_kelvin_as_delta` at `src/main.qz:1:26`.

Fix (`accept/`): write the delta `2ddegC`.
