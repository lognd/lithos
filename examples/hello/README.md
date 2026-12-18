# hello

The first program of [First programs](../../docs/spec/quartzite/00_front/01_first_programs.md) that
is not an LED: print `hello, world` out a serial port. **This toolchain cannot do that yet.** What is
here is the part that works, and the part that does not, kept as text.

**The image initialises the port and prints nothing.** Exit 0 below means the empty task and the port
setup were accepted; the image sends no byte. Do not read this example as a working "hello, world".

```
lithos.toml                     the workspace manifest (the blinky layout)
board/sensor_board.cup          the board (cuprite): usart1 on pa9 and pa10
hello/hello.qz                  the firmware: takes and initialises usart1; the task body is empty
hello/gaps/hello.qz.gap         the real program (split, Usart<Tx>, print); qz does not read it
hello/tests/hello_prints.qz     a simulation test: written, not executed
pkgs/                           vendored packages (the serial fixture rows are laid over lib.st)
```

## Run it

From this directory, after `cargo build -p cup -p qz` at the repository root:

```
../../target/debug/cup check
../../target/debug/qz check
../../target/debug/qz build
../../target/debug/qz test
```

If you set `CARGO_TARGET_DIR`, replace `../../target` with that directory. Show the exit status
with `echo $?` (Git Bash) or `$LASTEXITCODE` (PowerShell).

`cup check` prints, to stderr, a `not checked:` line and an `unchecked claims:` line, then
`cuprite:sensor_board@b -> .lithos/run/board/cuprite/sensor_board@b.board_netlist.lart` and
`check: 0 error, 0 report; exit 0` (see [Using cup](../../docs/using_cup.md)). `qz build` writes
`derived/quartzite/hello/@default.elf`, `@default.lir` and `@default.annotation.json`, and lists the
32 release checks it did not run. `qz test` is run from this directory: it prints
`tests: executed 0 (passed 0, failed 0), waived 0, refused 0, not executed 1`, a `qz: not built:`
line for `hello/tests/hello_prints.qz`, and exits 3. `hello/gaps/hello.qz.gap` is never read: `qz`
reads only `.qz` files.

`qz check` and `qz build` end exit 0 (the empty task and the port setup were accepted). Both print
`usart usart1: 8n1, baud 115200 asked, 115176 given (brr 1476), tx_queue 64 (not allocated: the transmit path is not built)`;
that line is the report of the port setup, not output of the program, which prints nothing.

## What works

- `board.usart1.take(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10)` is checked
  and lowered: clock gate, the divisor (115176 baud given, within the 2 percent limit), frame, enables and
  the pin functions are in the image.

## What does not, with the first message `qz` gives

- `let (tx, rx) = uart.split();` -- `qz: not built: ... '(' is not built by this toolchain` (a tuple `let`).
- `task greet(out: Usart<Tx>)` -- `qz: not built: ... 'Usart' is not built by this toolchain: the parameter type 'Usart<Tx>'`.
- `uart.print(..)` in a task body -- `R20201 name_unresolved` (a top-level `let` handle is not visible to a task).
- `print` with a string literal or `{x}` interpolation, the transmit queue and the interrupt: not reached;
  not built ([quartzite 19.1](../../docs/spec/quartzite/04_execution_model/s19_resources_handles_typestate_and_dma/00_19_resources_handles_typestate_and_dma.md) states them; the transmit path is not implemented).
- Nothing is observed: the emulator has no serial port model, so no byte is ever seen on the line, and
  `qz test` runs nothing (`tests: executed 0 ... not executed 1`, exit 3). The test is counted as not executed,
  never as passed, and it asserts line activity only (no probe decodes a frame), not the bytes.

The image initialises the port and prints nothing (see the top of this page).
