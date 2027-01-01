# 20.4 The `runtime` block (rule 14)

Status: current

```quartzite
runtime {
    tick: periodic(board.tim6, at: 1kHz),  // consumed; `every`, `tick()`, `within`, `debounce(d)` lower on it
    dispatch: [board.pendsv, board.spare(0), board.spare(1)],  // a pool: the first n are used for the n derived task levels
    budget_timer: board.tim7,  // execution-time monitor
    stack: board.sram1[0x7000..0x8000],  // the system stack region (section 24 bound is checked against it)
    frames: board.sram1.static,  // where task frames and store-mode state live
    init: [zero(.bss), copy(.data, from: flash)],  // crt0, named; without `zero` every static needs an initializer or `noinit`
    vectors: board.image.app,
    idle: wfi,  // or `loop`, or `sleep(stop1)` (a mode of the part's sleep table)
    fpu: save_in_isr(false),
    panic: reset_after(blackbox),  // section 23.3
    timing: measured,                                // the timing posture; the WCET gap is the A5 release term, not a waiver (0.1, 21.3)
}
```

