### Q25008 literal_inexact_float_store
Status: current

Rule: decimal or const literal not exact in a float destination, no rounding written (quartzite 2.3, 9). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const gain: f32 = 0.1;
```
Expected: `Q25008 literal_inexact_float_store` at `src/main.qz:1:19`.

Fix (`accept/`): write `0.1.to(f32, .round)`.
