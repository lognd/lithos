+++
id = "01MAP544KYA7MQ7Z53WMDM1HB5"
title = "On a core without a priority threshold every masked region masks all interrupts"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:49Z"
updated = "2026-12-25T08:46:06Z"
idempotency_key = "plan-1-0-C-131"
aliases = ["plan C-131"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZG8S32VGD4ZSS1HV858E"

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP5X8E8ZJV29246D7AGRR95"

[[acceptance]]
text = "With `masking: global` a region saves PRIMASK, masks, and restores what it found, so an inner region does not open the outer one. The table counts each region against every row above it."
bound = false
+++

Part of: The runtime runs on the Cortex-M0+ of an RP2040.

Rules: 21.1.

Red test: quartzite-mid::body.rs::a_region_on_a_global_mask_core_restores_the_mask_it_found.

Rulings: C-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

`raise_for` in lower.rs accepts `threshold` alone today. No barrier is needed after the mask instruction (ARM AN321). A bus transaction keeps its ceiling by a word that the dispatchers read, not by this mask.
