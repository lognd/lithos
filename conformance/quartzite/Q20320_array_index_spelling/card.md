### Q20320 array_index_spelling
Status: current

Rule: the C habit `buf: u8[64]` parses as an index in a parameter list but is no type. An array type writes its length first (`[64]u8`); the message says the written form reads as an index and does not name the state reading. Slices are not part of this release. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(buf: u8[64]) { }
```
Expected: `Q20320 array_index_spelling` at `src/main.qz:1:14`.

Accept (`accept/`): `fn pick(buf: [64]u8) { }`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
