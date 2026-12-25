+++
id = "01MAP5WY7FGC5B4WG2EMG7VAZ6"
title = "The sleep modes of the G474 state what runs, what wakes the core and how long that takes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:22Z"
updated = "2026-12-25T08:43:22Z"
idempotency_key = "plan-1-0-H-058"
aliases = ["plan H-058"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WVR5RM79WK4SHWM20FGK"

[[links]]
kind = "blocked-by"
target = "01MAP5WXXPRHFRE3F8BGGP0138"

[[acceptance]]
text = "One row each for sleep, stop0, stop1 and stop2 gives the clocks and blocks that run, the sources that wake, the wake time as a limit and the current as a range; a sequence leads from HSI16 back to the clock row of the program; a serial port names the kernel clock with which its start bit wakes the core, and stop modes in which it cannot."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 20.6; 21.1.

Red test: quartzite-front::facts::stop1_names_what_wakes_it.

For ~36XX2ZY (C-121) (owner of Q07117), ~Y68Z158 (C-123), ~9D88Z88 (D-146) and ~BPJQY2A (V-044). RM0440 chapter 6 (table of modes), DS12288 wake times and currents. A USART wakes from stop 0 and stop 1 only, on HSI16 or LSE. IWDG goes on in stop unless an option bit stops it.
