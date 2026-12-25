+++
id = "01MAP54CG4N0VEX01VTZ9VWTYY"
title = "pico_adc samples three inputs without a gap and shows them on LED and serial port"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:57Z"
updated = "2026-12-25T08:46:12Z"
idempotency_key = "plan-1-0-D-156"
aliases = ["plan D-156"]
labels = ["1.0", "area-d", "creates:examples/pico_adc/**", "creates:crates/quartzite/qz/tests/three_programs.rs"]
scope = ["examples/pico_adc/**", "crates/quartzite/qz/tests/three_programs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP5424MMXTMW19GQDFT1GZD"

[[links]]
kind = "blocked-by"
target = "01MAP544A9VF8PYEVXE52RBEY7"

[[links]]
kind = "blocked-by"
target = "01MAP545G2VBCT4H04XBWBMY3R"

[[links]]
kind = "blocked-by"
target = "01MAP545S9E3PNE9ZTXAPGRP0E"

[[links]]
kind = "blocked-by"
target = "01MAP546NSXC14G7SBEG9JYQX6"

[[links]]
kind = "blocked-by"
target = "01MAP546Z966P7JWZP7GEP1PNY"

[[links]]
kind = "blocked-by"
target = "01MAP5478Y5067VC6BKF9YT99M"

[[links]]
kind = "blocked-by"
target = "01MAP547VYNMNGDJ4A936N5Y9E"

[[links]]
kind = "blocked-by"
target = "01MAP5485A6HQCQVZDE58161DB"

[[links]]
kind = "blocked-by"
target = "01MAP549B1Q7DW1SJ86WBGS7C2"

[[links]]
kind = "blocked-by"
target = "01MAP549MFKEVRZWJZWDXGESWC"

[[links]]
kind = "blocked-by"
target = "01MAP5XBJ87S7BNBNR99SVMN65"

[[links]]
kind = "blocked-by"
target = "01MAP5XC5VBNBH7M6BGZGT9A92"

[[links]]
kind = "blocked-by"
target = "01MAP5XCFS184X1Z081TTAZ92Q"

[[links]]
kind = "blocked-by"
target = "01MAP5XD45FNCNPZ6G0NB794KA"

[[acceptance]]
text = "Two chained DMA channels fill the two halves of a ring with 10,000 samples a second for each input. A task takes mean, least and greatest of each half and sends the last ones once a second on gpio0; the LED is as bright as the first input is high. With a counter in place of the converter no sample of 60 s is lost or doubled."
bound = false
+++

Part of: Three new programs run on three other processors.

Rules: quartzite 19.1, 22.2.

Red test: qz::three_programs::pico_adc_loses_no_sample_in_a_minute.

The LED is there because a Pico alone has no serial port one could read: gpio0 needs an adapter. The mean of a half is a sum in 32 bits and one shift, since the core has no divide.
