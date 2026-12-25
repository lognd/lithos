# fade

An LED on a timer channel, faded through eight literal duty steps by PWM. The third program of the quartzite first
programs, built as a workspace.

```
lithos.toml                     the only workspace manifest
board/first_fade.cup            the board: the led net on u2.pa5 as tim2.ch1
fade/fade.qz                    the firmware: claim tim2 at 1 kHz, one pwm channel, a task that steps the duty every 100 ms
fade/tests/fade_steps.qz        a simulation test (not run)
pkgs/                           vendored packages, with the edits below
```

## Run it

From this directory, after `cargo build -p cup -p qz` at the repository root:

```
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
```

## Fixture edits in this copy of pkgs/

The blinky packages do not give `tim2` a PWM capability, so this example's copy of `pkgs/` differs from blinky's:

- `lib.st/stm32g474.qzf`: `pa5` gets the alternate function `tim2.ch1`; `tim2` gets `pwm`, a clock gate, a kernel
  clock and an update vector, with a new `tim2` row in the vector table.
- `lib.st/tim_gp32.qzp`: a timer block with the `start`, `channel1` and `duty1` sequences (and empty `repeat` and
  `outputs_on`).
- `lib.st/rcc_g4.qzp`: the `TIM2EN` bit of `APB1ENR1`.
- `lib.arm/nvic.qzp`: `SETENA_28` and the `IPR7` register.

These rows are fixture values, not verified against a data sheet.

## What is checked today

- `qz check` accepts the claim, the channel and the eight commits (it prints `pwm tim2: 1000 Hz edge ...` and a
  `commit fade:` line); `build` writes the ELF.
- A duty must be a literal or a call: a state variable or an array index as the duty is refused (not built), so the
  steps are an `if` ladder over a counter.

## What is not checked today

- The test is parsed, never run: `qz test` ends `not executed 1`, exit 3 (the emulator has no timer model).
- The fixture rows above; `cup check` runs no electrical rule check.
