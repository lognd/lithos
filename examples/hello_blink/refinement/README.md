# refinement: how blink.qz got to its final form

Three drafts of the firmware, each one a `blink/blink.qz` you can copy over the live file. The live file is step 3.
Each step below was run by copying it into a scratch workspace (never in this tree): `cup check`, `qz check` and
`qz build` all end `0 error, 0 report; exit 0` for steps 1 and 2, and for the live file.

| step | file | what changed | what catches a regression |
|---|---|---|---|
| 1 bringup | `step1_bringup/blink.qz` | a generous `budget 100us`, a slow watchdog (`every 1s startup 5s`) | `qz check` and `qz build` |
| 2 tightened | `step2_measured/blink.qz` | `budget 20us`, the figure carried from `examples/blinky`; it is not measured here | a task over budget is refused when budgets are measured; that needs `qz test` to execute, which it does not yet |
| 3 supervised | `../blink/blink.qz` | the watchdog tightened to `every 250ms startup 1.5s` | `qz check` and `qz build` |

Things measured while writing these steps, so you do not have to rediscover them:

- A `budget 1ms` is not built: `qz build` answers `a limit of this toolchain build` (`budget of ctx.blink beyond the
  counter of tim7`) and exits 3. `budget 200us` and below build, so step 1 uses 100us.
- A program with an `every` task and no `supervise` root is refused: `Q37202 decision_watchdog_missing`. Supervision
  therefore cannot be left out of step 1; it is made slow instead.

## Try breaking it

Do these in a scratch copy. Each output below was read from a real run.

Misspell the pin in `blink/blink.qz` (`run blink(board.ledd) ...`):

```
R20201 name_unresolved: `board.ledd` is not in scope at `21:11`. ...
check: 1 error, 0 report; exit 1
```

Delete ` budget 20us` from the `run` line: this is not a refusal with a code. `qz check` ends `exit 3` with
`not built: ... a run line without both every <d> and budget <d>`; the toolchain reads only periodic runs with a
written budget.

Add a second driver to the `led` net in `board/blink_board.cup`
(`net led: push_pull { u2.pa5 as gpio.out, u2.pa6 as gpio.out, r_led.p1, r_ledpd.p1 }`), then `cup check`:

```
C50301 driver_contention: Drivers `u2.pa5` and `u2.pa6` on net `led` can be enabled together at differing levels ...
check: 1 error, 0 report; exit 1
```

The `test led_contention expects driver_contention` item in `board/blink_board.cup` is read, but `cup check` lists
`test` among the rows it does not check, so that item is not evaluated. The refusal above comes from the net
itself, not from the test.

## Not built

`#![profile(...)]`, measured budgets, `qz accept` and `qz explain`. `qz test` does not yet run the simulation tests
in `blink/tests/`; it reports them `not executed` and exits 3.
