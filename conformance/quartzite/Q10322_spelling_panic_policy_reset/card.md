### Q10322 spelling_panic_policy_reset
Status: current

Rule: panic policy `reset` instead of reset_system (quartzite 2.6, 23.3). Layer: quartzite stage 1 (CST/AST).

Refusing source (`refuse/src/main.qz`):
```quartzite
runtime {
    tick: periodic(board.tim6, at: 100kHz), cache: [art_i, art_d],
    dispatch: [board.pendsv, board.spare(0)], budget_timer: board.tim7,
    stack: board.sram1[0x6000..0x8000], frames: board.sram1.static, init: [zero(.bss), copy(.data, from: flash)],
    vectors: board.image.app, idle: wfi, fpu: save_in_isr(false),
    panic: reset, timing: measured,
}
task beat() { }
run beat() every 10ms deadline 10ms budget 5us;
```
Expected: `Q10322 spelling_panic_policy_reset` at `src/main.qz:6:12`.

Fix (`accept/`): write `panic: reset_system` (23.3: `halt | reset_system | reset_after(blackbox)`).

Why this source: The block is the G.1 `runtime` with the CARDS prelude tick (`board.tim6 at 100kHz periodic`); main.qz writes `runtime`, so the prelude omits its own (decision N14-Q167). The refusing source is 11 lines.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
