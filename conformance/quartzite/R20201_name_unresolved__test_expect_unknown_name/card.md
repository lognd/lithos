### R20201 name_unresolved
Status: current

Rule: R20201 name_unresolved. Construct under test: an `expect` reading a name nothing declares (quartzite 28.4, decision N14-L469). Layer: quartzite stage 2, the name check of a member's test files; `qz check` and `qz test` both run it. The design is `examples/blinky`.

Refusing source (`refuse/src/main.qz`): `expect e: nonsense == 1;`: no probe, test-local, task, shared or board name `nonsense`. Expected: `R20201 name_unresolved` at `src/main.qz:2:15`.

Fix (`accept/`): the expect reads a declared probe.
