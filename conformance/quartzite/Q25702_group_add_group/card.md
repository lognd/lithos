### Q25702 group_add_group
Status: current

Rule: group + group (quartzite 14.3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn sum(a: rot2<u16>, b: rot2<u16>) -> rot2<u16> { a + b }
```
Expected: `Q25702 group_add_group` at `src/main.qz:1:53`.

Fix (`accept/`): compose with `*`.
