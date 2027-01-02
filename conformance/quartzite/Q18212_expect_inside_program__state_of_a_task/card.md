### Q18212 expect_inside_program
Status: current

Rule: Q18212 expect_inside_program. Construct under test: an `expect` reading the state of a task (quartzite 28.4, decision N14-L469). Layer: quartzite stage 2, the name check of a member's test files; `qz check` and `qz test` both run it. The design is `examples/blinky`.

Refusing source (`refuse/src/main.qz`): `expect e: blink.on == 1;`: `blink.on` is program state, not a declared probe. Expected: `Q18212 expect_inside_program` at `src/main.qz:2:15`.

Fix (`accept/`): the expect reads a probe declared on a board net.
