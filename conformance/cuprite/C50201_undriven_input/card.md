Status: current

Rule: E2: every signal net with a non-`analog` input member has a driver in every mode, and every `safe` net (7.3) is at its off level in `firmware_absent` (a supervised wired-AND enable net passes by its CU-B2 exception instead), which no waiver admits.

Refused, `C50201 undriven_input`: `net n: push_pull { b.i, c.i }` (src/board.cup)

Fix: `part a: generic.gpio_out;` (src/board.cup); `net n: push_pull { a.o, b.i, c.i }` (src/board.cup)
