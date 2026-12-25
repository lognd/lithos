### C50104 member_not_a_line
Status: current

Rule: a member of a net names a line: `<part>.<pin>`, `<port>.<role>` or `<inst>.<port>.<role>`. A port without its role is not a line (7.3, 7.5 E1, decision N14-C197). Layer: cuprite stage 5 (E1).

Refusing source (`refuse/src/board.cup`): `net d: push_pull { u1.o, ch.din }`. `ch.din` is a `Signal` port; its one line is `sig`.

Expected: `C50104 member_not_a_line` at `src/board.cup:14:28` (the member); the message names the port and its lines and says what to write, `ch.din.sig`.

Fix (`accept/`): `ch.din.sig`.

No check raises this code yet: today `cup check` stops at the member as not built.
