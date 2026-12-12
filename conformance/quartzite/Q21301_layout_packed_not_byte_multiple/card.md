### Q21301 layout_packed_not_byte_multiple
Status: current

Rule: packed layout in a byte layout not a whole number of bytes (quartzite 4.2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
layout Bits4: u4 { a: bool, b: bool, _: u2 }
layout Pkt: be { hdr: Bits4, len: u8 }
```
Expected: `Q21301 layout_packed_not_byte_multiple` at `src/main.qz:2:18`.

Fix (`accept/`): pad the packed layout to a whole byte with a written reserved field (no silent padding, 4.2).
