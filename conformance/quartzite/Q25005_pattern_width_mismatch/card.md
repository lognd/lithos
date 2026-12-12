### Q25005 pattern_width_mismatch
Status: current

Rule: hex/binary pattern wider than the target (quartzite 2.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const mask: u8 = 0x1F0;
```
Expected: `Q25005 pattern_width_mismatch` at `src/main.qz:1:18`.

Fix (`accept/`): write a pattern no wider than `u8`.
