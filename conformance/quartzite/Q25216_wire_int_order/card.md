### Q25216 wire_int_order
Status: current

Rule: order on a wire integer (quartzite 4.1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn bigger(x: be16, y: be16) -> bool { x > y }
```
Expected: `Q25216 wire_int_order` at `src/main.qz:1:41`.

Fix (`accept/`): compare native values, `.to_native()`.
