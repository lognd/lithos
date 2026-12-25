+++
id = "01MAP5485A6HQCQVZDE58161DB"
title = "Two chained DMA channels empty the converter queue of the RP2040 without a gap"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:53Z"
updated = "2026-12-25T08:46:09Z"
idempotency_key = "plan-1-0-V-061"
aliases = ["plan V-061"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/rp2040/adc.rs", "creates:crates/quartzite/quartzite-world/src/rp2040/dma.rs", "creates:crates/quartzite/quartzite-world/tests/rp2040_adc.rs"]
scope = ["crates/quartzite/quartzite-world/src/rp2040/adc.rs", "crates/quartzite/quartzite-world/src/rp2040/dma.rs", "crates/quartzite/quartzite-world/tests/rp2040_adc.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP52G63CM156PQTKD62SR87"

[[links]]
kind = "blocked-by"
target = "01MAP545G2VBCT4H04XBWBMY3R"

[[links]]
kind = "blocked-by"
target = "01MAP5XAMAW46WYE76895AM0ZC"

[[links]]
kind = "blocked-by"
target = "01MAP5XBJ87S7BNBNR99SVMN65"

[[links]]
kind = "blocked-by"
target = "01MAP5XC5VBNBH7M6BGZGT9A92"

[[acceptance]]
text = "At 500 000 samples a second pico_adc fills two buffers in turn, and a ramp on the pin shows no lost and no doubled sample over 100 ms. With the chain taken out the queue overflows and its flag is set."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 12.2; 19.4.

Red test: quartzite-world::rp2040_adc::no_sample_is_lost_between_two_buffers.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The converter runs from its own 48 MHz clock, 96 clocks for a sample. A chained channel starts with the write address where it stopped: the driver has to set it again in time, and the model has to show it when it does not.
