# 1. A complete program

Status: current

A battery, temperature and console monitor on a Cortex-M4 board with an I2C IMU. Everything referenced is defined later; read it for the shape. The smallest programs are [First programs](../../00_front/01_first_programs.md) (four, each complete with its board) and Appendix G.0 (a blink three ways, with its cost). This is a v0 program (0.5); 1.1 shows what tier v0.5 adds, and 1.2 checks the program line by line against the rules.

```quartzite
use cuprite:monitor_board@r1.board_netlist as board;   // the cuprite board carry: nets, parts, rails, crystal, boot record (16.1, 27.6)
policy { ..std.policy, task.budget: explicit, task.deadline: period, startup.identity: check, pins.unused: pull_down, waivers: 1 }   // the language's opinions, named once (27.5)

// ---- what the generated code may consume ------------------------------------
runtime {
    tick: periodic(board.tim6, at: 1kHz),
    dispatch: [board.pendsv, board.spare(0), board.spare(1), board.spare(2), board.spare(3)],
    budget_timer: board.tim7, // execution-time monitor (20.4)
    stack: board.sram1[0x7000..0x8000],
    frames: board.sram1.static,
    init: [zero(.bss), copy(.data, from: flash)],
    vectors: board.image.app,
    cache: [art_i, art_d],    // the part's flash-interface caches (20.4)
    idle: wfi,
    fpu: save_in_isr(false),
    panic: reset_after(blackbox),
    timing: measured,         // no static WCET in v0: WCET is the A5 release premise (0.1)
}
budget { flash: 60KiB, ram: 12KiB, stack: 2KiB, width: 32bit, softfloat: 0 }

// ---- sensors -------------------------------------------------------------------
let batt = board.adc1.ch(4).sense(ref: board.vrefint, rails: 3, noise: 2count,
               bandwidth: .dc assumed(because: "a battery moves over minutes; sampled at 1 Hz", expires: "2027-06-30"),
               divider: board.batt_div.ratio,                 // V_pin / V_batt, from the netlist (rule 6)
               map: |counts| (counts * ref / divider).div(4096, .round, to: mV<u16>));
let imu = board.i2c1.part(bno055, at: 0x28, reset: via(register: sys_trigger.rst_sys), mode: .imu)
              on .init_error -> degrade;                           // absent IMU -> thermo does not start (12.3)

// ---- shared state --------------------------------------------------------------
shared batt_mv: mV<u16> +/- auto = 0mV;                       // the reading's bound travels with it (10.1)
shared temp_c: degC<i8> +/- auto = 0degC on .fault -> init;    // written by a restartable task (23.3)
shared rx_q: queue<u8, 64> = .empty;                       // software FIFO (21.1)
let cause = board.reset_cause;                                 // consumed at startup (16.2)

// ---- contexts ------------------------------------------------------------------
task blink(led: Pin[Output]) { static on: bool = false; on = not on; led.set(on); }

task monitor(batt: Sensor<mV<u16> +/- auto>, mv: shared mV<u16> +/- auto, buzzer: Pin[Output]) {
    static low: bool hyst(on: hi < 3100mV, off: lo > 3500mV, trip_within: 300mV) = false;
    let r = batt.read() within 2ms catch return;                 // (mV<u16> +/- e)!(Timeout | Clipped)
    mv.write(r);                                                  // lock + store; the bound is in the type
    low.feed(r);                                                  // a hyst store takes a sample of another type: feed, not = (10.2)
    if low { buzzer.pulse(100ms); }
}

task thermo(imu: Sensor<auto>, t: shared degC<i8> +/- auto) {
    let r = imu.temp.read() catch return;                         // (degC<i8> +/- e)!(BusError | Nack)
    t.write(r);
}

fn on_rx(uart: Usart<Rx>, q: shared queue<u8, 64>) inside interrupt {
    let r = uart.rxd.take() catch return;                         // Rx!(Framing | Noise): this USART's profile says ORE keeps_data (20.2: std layout, fields byte, lost)
    _ = r.lost;                                                   // must-use; console input, a lost keystroke is retyped
    lock q { q.push(r.byte) orelse q.push_overwrite(r.byte); }
}

task console(uart: Usart<Tx>, q: shared queue<u8, 64>, mv: shared mV<u16> +/- auto, cause: &ResetCause) {
    uart.print("reset: {cause}\n");
    loop {
        await not q.is_empty();
        let b = q.pop() orelse continue;
        if b == 0x0D { let v = mv.read(); uart.print("batt {v:mV}\n"); }   // prints nominal +/- bound
    }
}

// ---- wiring --------------------------------------------------------------------
let uart = board.usart1.claim(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);
let (tx, rx) = uart.split();

run blink(board.led)                              every 500ms budget 20us;
run monitor(batt, batt_mv, board.buzzer)          every 1s    budget 3ms   frame 128B;
run thermo(imu, temp_c)                           every 100ms budget 400us frame 64B
                                                  on .fault -> restart(max: 3, within: 10s, then: panic);
run console(tx, rx_q, batt_mv, &cause)            background;
board.usart1.rxne -> on_rx(rx, rx_q)              budget 2us;

watchdog board.iwdg every 250ms startup 1.5s { watch blink; watch monitor; watch thermo within 2s; }
```

Not in this program and never needed: `volatile`, `cli()/sei()`, `ISR(..)` names, a vector table, `VTOR`, `TRGO` or `DMAMUX` writes, a DMA request number, `UBRR`/`BRR`, `F_CPU`, `CPOL/CPHA`, a float in an ISR, a watchdog kick (the startup kicks during the IMU's settle are generated), a Schmitt state machine, the IMU's page select, reset sequence, 650 ms settle and operating-mode write, the I2C bus-recovery clocks after a warm reset, the USART overrun-flag clear, the ADC sampling time for a 25 kOhm source, a `Default_Handler` that spins, a priority number, a restart counter. What *is* in it that C hides: the runtime's resources (eleven lines, each a `claim`, one the timing posture), the policy line, each task's budget and fault policy, the `watchdog` line with the alive bound of each watched task, the uncertainty of every stored reading, what happens when the IMU is absent, and which task may be restarted alone and how often. Priorities are derived from the deadlines (handlers from their own deadlines, 20.1: the two `i2c1` driver handlers 22.5 us, `on_rx` and the TX driver 86.8 us, the tick 1 ms, `adc1` 2 ms; tasks `thermo` 100 ms, `blink` 500 ms, `monitor` 1 s; then the restart supervisor and background) and printed in the report.

