### Q20320 array_index_spelling
Status: current

Rule: the C habit `buf: u8[64]` (any type name, primitive or user, `Foo[3]`, followed by an integer-literal bracket in a type position; a name in the bracket, `Foo[N]`, is not read) parses as an index in a parameter list but is no type. An array type writes its length first (`[64]u8`); the message says the written form reads as an index and does not name the state reading. Slices are not part of this release. Layer: quartzite stage 2 (release 2).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn pick(buf: u8[64]) { }
```
Expected: `Q20320 array_index_spelling` at `src/main.qz:1:14` and `src/main.qz:2:15` (`Foo[3]`).

Accept (`accept/`): `fn pick(buf: [64]u8) { }`, `Foo[N]`, `Foo[Open]`. Run by `crates/quartzite/quartzite-front/tests/diag.rs`.
