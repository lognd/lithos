### Q18212 expect_inside_program
Status: current

Rule: `expect` reads something other than a declared probe or a test-local value (quartzite 28.4). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
shared count: u16 = 0;
test reads_state runs [sim] {
    expect zero: count == 0;
}
```
Expected: `Q18212 expect_inside_program` at `src/main.qz:3:18`.

Fix (`accept/`): expect on a test-local value (or a declared probe), not program state.
