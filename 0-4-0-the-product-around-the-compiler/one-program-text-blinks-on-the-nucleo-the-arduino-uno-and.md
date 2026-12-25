+++
id = "01MAP54DG5N0JVYHYZGQ9C7890"
title = "One program text blinks on the Nucleo, the Arduino Uno and the Raspberry Pi Pico"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:58Z"
updated = "2026-12-25T08:29:58Z"
idempotency_key = "plan-1-0-D-032"
aliases = ["plan D-032"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/new.rs", "creates:crates/lithos/lithos-cli/tests/new_verb.rs", "creates:packages/boards/**"]
scope = ["crates/lithos/lithos-cli/src/new.rs", "crates/lithos/lithos-cli/tests/new_verb.rs", "packages/boards/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTW2YF6S6AHAR1KJZYVY"

[[links]]
kind = "blocked-by"
target = "01MAP53WTYG5YBS6S49F0EZ61A"

[[links]]
kind = "blocked-by"
target = "01MAP53XDJCWCVFRSM2P4MF6JC"

[[links]]
kind = "blocked-by"
target = "01MAP53Y14MP75VN4REDAP0HYA"

[[links]]
kind = "blocked-by"
target = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP544A9VF8PYEVXE52RBEY7"

[[links]]
kind = "blocked-by"
target = "01MAP545G2VBCT4H04XBWBMY3R"

[[links]]
kind = "blocked-by"
target = "01MAP5462RNTR8R1ZFMP5T297H"

[[links]]
kind = "blocked-by"
target = "01MAP5478Y5067VC6BKF9YT99M"

[[links]]
kind = "blocked-by"
target = "01MAP547VYNMNGDJ4A936N5Y9E"

[[links]]
kind = "blocked-by"
target = "01MAP549B1Q7DW1SJ86WBGS7C2"

[[links]]
kind = "blocked-by"
target = "01MAP549XM7W6Y43NWYC702GAN"

[[links]]
kind = "blocked-by"
target = "01MAP54A787AEMZ1E45C8T2RRW"

[[links]]
kind = "blocked-by"
target = "01MAP54B95KYN1JY160Z20G43G"

[[links]]
kind = "blocked-by"
target = "01MAP54BJT73ED1SJPF93Y7RJE"

[[links]]
kind = "blocked-by"
target = "01MAP54BW8R61Y0SPWE487X8GV"

[[acceptance]]
text = "`lithos new` with `--board uno_r3` and with `--board pico` gives the same blink.qz and the same test as for the Nucleo but for the board named in the first line, and `lithos test` ends with 0 in each of the three."
bound = false
+++

Part of: `lithos new` makes a project that checks, builds and passes its test at once.

Rules: lithos 10.1.

Red test: lithos-cli::new_verb::three_boards_get_one_program.

Rulings: D-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

The LED is pb5 on the Uno and gpio25 on the Pico; the net has one name, so the program does not change. The LED of a Pico W hangs on its radio chip: `--board pico_w` is refused with this sentence.
