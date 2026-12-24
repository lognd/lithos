// NOT BUILT, NOT CHECKED. The button program of quartzite first programs 2, kept as text because this toolchain
// cannot build it. `qz` does not read this file. It is the release form of the program: the profile line is deleted
// and each decision it would default is written (the runtime, `let cause`, the waiver, `supervise`), as in examples/blinky.
//
// First refusal, with the file saved as button/button.qz (no code: an uncoded `not built` line, exit 3):
//   qz: not built: button/button.qz:2:208: `..=` is not built by this toolchain: `..=` here; this toolchain reads a value: a path, a call, `[..]`, a number, a quantity or a string
// (the policy key `input.bounce: ..=10ms` on line 2). With that key deleted the next first refusal is:
//   qz: not built: button/button.qz:19:18: `Input` is not built by this toolchain: the parameter type `Input`; a parameter `<name>: <type>`, a type being `Output`, `Pwm`, `&ResetCause`, `Sensor<Q>`, `Latest<T>`, `shared <T>` or `Saturating<Pwm3>` is read
// With `Input` replaced by `Output`, `.pressed()` by `true` and `debounce(..)` deleted, the refusal is on the net, not the program:
//   qz: not built: button/button.qz:26:12: `btn` is not built by this toolchain: net type open_drain, needed by net `btn`
// `.pressed()` and `debounce(..)` are not reached: nothing in the front reads either word.
//
use cuprite:first_btn@a.board_netlist as board;       // the board in board/first_btn.cup (a member of this workspace)
policy { ..std.policy, task.budget: explicit, task.deadline: period, startup.identity: unchecked assumed(because: "the board states no identity to compare", expires: "2027-12-31"), waivers: 1, input.bounce: ..=10ms }

runtime {
    tick: periodic(board.tim6, at: 1kHz),
    dispatch: [board.pendsv, board.spare(0), board.spare(1), board.spare(2), board.spare(3)],
    budget_timer: board.tim7,
    stack: board.sram1[0x7000..0x8000],
    frames: board.sram1.static,
    init: [zero(.bss), copy(.data, from: flash)],
    vectors: board.image.app,
    cache: [art_i, art_d],
    idle: wfi,
    fpu: save_in_isr(false),
    panic: reset_after(blackbox),
    timing: measured,
}
let cause = board.reset_cause;
task button(btn: Input, led: Output) {
    static pressed: bool debounce(20ms) = false;
    state on: bool = false;
    let was = pressed;
    pressed = btn.pressed();
    if pressed and not was { on = not on; led.set(on); }
}
run button(board.btn, board.led) every 5ms budget 10us;
supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s { leaf button; }
