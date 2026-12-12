### Q03529 elec_output_on_undeclared_pin
Status: current

Rule: MCU pin configured as output that the board lists in `no_connect` or covers only by its `unused` line (quartzite 16.3). Layer: quartzite stage 0 (fact DB).

Refusing source (`refuse/src/main.qz`):
```quartzite
let dbg = board.pb1.output(initial: false);
```
Expected: `Q03529 elec_output_on_undeclared_pin` at `src/main.qz:1:11`.

Fix (`accept/`): stop driving `pb1` (delete the line); the other fix, a net for it, is a board change.

Note: esc_a covers its remaining MCU pins with `unused mcu: analog;` (cuprite 7.19 excerpt comment); `pb1` is one of them on the 48-pin part.
