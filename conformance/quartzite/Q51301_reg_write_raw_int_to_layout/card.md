### Q51301 reg_write_raw_int_to_layout

Status: current

Rule: a raw integer written to a register that has a layout (B6.2) (quartzite 6.1, 17.1). Layer: quartzite stage 5 (register and protocol access).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn frame_8n1() {
    ucsr0c.write(0x06);
}
```
Expected: `Q51301 reg_write_raw_int_to_layout` at `src/main.qz:2:18`.

Fix (`accept/`): write the fields: `ucsr0c.write(..reset, ucsz: .bits8);`.

The target is an ATmega328P (`ucsr0c` and its layout `Ucsr0c` are part-profile facts; DEFECTS.md item 2).

Test:
```toml
schema = 1
code = "Q51301"
slug = "reg_write_raw_int_to_layout"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:18"
message_contains = ["UCSR0C", "layout"]
witness = {}
[accept]
allow = []
```
