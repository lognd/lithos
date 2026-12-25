+++
id = "01MAP549MFKEVRZWJZWDXGESWC"
title = "Serial port and PWM slices of the RP2040 drive their pins as the data sheet says"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:54Z"
updated = "2026-12-25T08:46:10Z"
idempotency_key = "plan-1-0-V-062"
aliases = ["plan V-062"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/rp2040/uart.rs", "creates:crates/quartzite/quartzite-world/src/rp2040/pwm.rs", "creates:crates/quartzite/quartzite-world/tests/rp2040_serial.rs"]
scope = ["crates/quartzite/quartzite-world/src/rp2040/uart.rs", "crates/quartzite/quartzite-world/src/rp2040/pwm.rs", "crates/quartzite/quartzite-world/tests/rp2040_serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHCWGRJ9BENJ65GNDS2T"

[[links]]
kind = "blocked-by"
target = "01MAP545G2VBCT4H04XBWBMY3R"

[[links]]
kind = "blocked-by"
target = "01MAP5XBW19D6VK3PXKC2NYTW9"

[[links]]
kind = "blocked-by"
target = "01MAP5XCFS184X1Z081TTAZ92Q"

[[acceptance]]
text = "pico_adc prints its line at 115200 baud with the divider 67 and 52/64, and the terminal reads it. A slice with wrap 12499 gives 10 kHz from 125 MHz, and a new level shows from the next wrap on."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 12.3; 20.1.

Red test: quartzite-world::rp2040_serial::the_terminal_reads_a_line_at_115200_baud.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

A write of the baud registers takes effect only with a write of the line control register after it: that is how the ARM PL011 works, and a driver that forgets it runs at the old rate.
