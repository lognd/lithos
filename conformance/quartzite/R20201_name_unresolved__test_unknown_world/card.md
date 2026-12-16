### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: a `world` statement naming a world no file declares (quartzite 28.4, decision N14-L469). Layer: quartzite stage 2, the name check of a member's test files; `qz check` and `qz test` both run it. The design is `examples/blinky`.

Refusing source (`refuse/src/main.qz`): `world nowhere;` with no `world nowhere { .. }` in the test files. Expected: `R20201 name_unresolved` at `src/main.qz:2:11`.

Fix (`accept/`): the world is declared as a file item.
