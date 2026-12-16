### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: drive on a net the board does not have (quartzite 28.4, decision N14-L469). Layer: quartzite stage 2, the name check of a member's test files; `qz check` and `qz test` both run it. The design is `examples/blinky`.

Refusing source (`refuse/src/main.qz`): `drive board.no_such_net` where the carry has no such name. Expected: `R20201 name_unresolved` at `src/main.qz:2:11`.

Fix (`accept/`): `board.led` is a net of the carry.
