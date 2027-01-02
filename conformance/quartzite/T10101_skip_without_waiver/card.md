### T10101 skip_without_waiver
Status: current

Rule: a `test` item with `skip` and no `assumed(..)` waiver is refused by `qz test` (quartzite 28.4, lithos 11.2). A `skip assumed(..)` is counted as waived, never as passed. Layer: quartzite runner (decision N14-L474).

Refusing source (`refuse/src/main.qz`):
```quartzite
test idle skip {
}
```
Expected: `T10101 skip_without_waiver` at `src/main.qz:1:1`, naming the test.

Fix (`accept/`): `skip assumed(because: "..", expires: "..")`; the run lists it as waived.
