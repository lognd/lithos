+++
id = "01MAP5XD45FNCNPZ6G0NB794KA"
title = "The counts in a ring become volts by the chain of the board"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:37Z"
updated = "2026-12-25T08:43:37Z"
idempotency_key = "plan-1-0-H-159"
aliases = ["plan H-159"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/body/sense.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51ZRGPY5DQNNCVXSJ5DKJ"

[[links]]
kind = "blocked-by"
target = "01MAP5WKNYN6P3C5W93VEP40FG"

[[acceptance]]
text = "In pico_adc `chain.volts(samples[i])` gives for each of 4,096 counts the value that `read()` would give, with the band of the reference in its bound; the mean of 32 counts has a bound no wider than the widest of them; a ring that is bound to another chain is refused."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 12.1; E-Q10.

Red test: quartzite-mid::body::a_count_of_a_ring_reads_like_the_sensor.

The map of a chain is affine with a bound that grows with the count (body/sense.rs): a mean keeps it, because each term has the same kind of error. The reference of a Pico is its supply of 3.3 V with the band of the regulator (~64F35PX (U-132)).
