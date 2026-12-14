### Q10336 spelling_waiver_measured
Status: current

Rule: measured(because:) or timing: measured assumed(..) instead of timing: measured (quartzite 2.6, 0.1). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
runtime {
    tick: periodic(board.tim6, at: 100kHz), cache: [art_i, art_d],
    dispatch: [board.pendsv, board.spare(0)], budget_timer: board.tim7,
    stack: board.sram1[0x6000..0x8000], frames: board.sram1.static, init: [zero(.bss), copy(.data, from: flash)],
    vectors: board.image.app, idle: wfi, fpu: save_in_isr(false),
    panic: reset_after(blackbox), timing: measured assumed(because: "conformance fixture", expires: "2099-12-31"),
}
task beat() { }
run beat() every 10ms deadline 10ms budget 5us;
```
Expected: `Q10336 spelling_waiver_measured` at `src/main.qz:6:52`.

Fix (`accept/`): write `timing: measured` with no suffix (fix-it of the row; the WCET premise is the A5 release term, 0.1).

Why this source: The G.1 `runtime` block with the CARDS prelude tick; main.qz writes `runtime`, so the prelude omits its own (decision N14-Q167).

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
