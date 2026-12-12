### Q25205 quantity_type_mismatch
Status: current

Rule: quantity type mismatch at a store (quartzite 7). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn set_tick(f: MHz<u8>) { }
const xosc: Hz<u32> = 12MHz;
fn start() { set_tick(xosc); }
```
Expected: `Q25205 quantity_type_mismatch` at `src/main.qz:3:23`.

Fix (`accept/`): convert with `.to(MHz<u8>, .exact)` (B3.x card).
