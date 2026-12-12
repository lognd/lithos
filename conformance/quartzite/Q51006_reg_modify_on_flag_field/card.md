### Q51006 reg_modify_on_flag_field

Status: current

Rule: `modify` on a register holding a `w1c` flag field (B6.1) (quartzite 6.1, 17.1). Layer: quartzite stage 5 (register and protocol access).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn ack_overflow() {
    tifr0.modify(|r| r | .tov0);
}
```
Expected: `Q51006 reg_modify_on_flag_field` at `src/main.qz:2:5`.

Fix (`accept/`): a single store: `tifr0.clear(.tov0);`.

The target is an ATmega328P (`tifr0` and its `w1c` field `tov0` are part-profile facts; DEFECTS.md item 2).

Test:
```toml
schema = 1
code = "Q51006"
slug = "reg_modify_on_flag_field"
emitter = "quartzite"
stage = 5
[[refuse]]
at = "src/main.qz:2:5"
message_contains = ["TIFR0", "w1c", "clear"]
witness = {}
[accept]
allow = []
```
