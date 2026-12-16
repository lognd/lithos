### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: drive on a parameter the task does not have (quartzite 28.4, decision N14-L469). Layer: quartzite stage 2, the name check of a member's test files; `qz check` and `qz test` both run it. The design is `examples/blinky`.

Refusing source (`refuse/src/main.qz`): `drive blink.lde`: `blink` is a task of the program and has no parameter `lde`. Expected: `R20201 name_unresolved` at `src/main.qz:2:11`.

Fix (`accept/`): `blink.led` is a parameter of the task `blink`.
