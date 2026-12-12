### Q10001 tier_construct_not_in_tier
Status: current

Rule: construct outside implemented tier (syntax) (quartzite 0.5). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
sequence led_pulse(pin) { steps { pin.set(true); pin.set(false); } }
```
Expected: `Q10001 tier_construct_not_in_tier` at `src/main.qz:1:1`.

Fix (`accept/`): move the sequence into a fact file through a `.qzpatch` with `because:` (18).
