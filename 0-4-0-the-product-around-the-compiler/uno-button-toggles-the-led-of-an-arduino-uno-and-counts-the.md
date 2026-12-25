+++
id = "01MAP54CWAWH5YVS4DDCR4KZ99"
title = "uno_button toggles the LED of an Arduino Uno and counts the presses on its serial port"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:57Z"
updated = "2026-12-25T08:46:13Z"
idempotency_key = "plan-1-0-D-151"
aliases = ["plan D-151"]
labels = ["1.0", "area-d", "creates:examples/uno_button/**", "creates:crates/quartzite/qz/tests/three_programs.rs"]
scope = ["examples/uno_button/**", "crates/quartzite/qz/tests/three_programs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVPATWMVCCW1YW5MB94Z"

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
target = "01MAP53YAKPK345169WYJAZGQG"

[[links]]
kind = "blocked-by"
target = "01MAP53Z6FHQMS1ZYW5KKN6ZNJ"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP5462RNTR8R1ZFMP5T297H"

[[links]]
kind = "blocked-by"
target = "01MAP548ESWKEW2XRXVWRK92HC"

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
target = "01MAP5XAADNG4T89A11XED7J2B"

[[links]]
kind = "blocked-by"
target = "01MAP5XDEBQ6DW9ZXGGTDKMTSG"

[[acceptance]]
text = "A button from pin 2 to ground toggles the LED on pin 13 once for each press and sends `press 12` at 57600 baud. The task has the text of examples/button plus the count. The image fits in 4 KB of flash and 256 bytes of RAM."
bound = false
+++

Part of: Three new programs run on three other processors.

Rules: quartzite 5.1, 19.1.

Red test: qz::three_programs::uno_button_counts_each_press_once.

115,200 baud is 2.1 percent off at 16 MHz and is refused without a tolerance in the claim (Q06101): 57,600 is 0.8 percent off. Few people have a second Uno: the README also shows the count on the LED.
