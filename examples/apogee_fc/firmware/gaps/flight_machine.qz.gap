// NOT BUILT, NOT CHECKED. The flight-state machine as the design means it, kept as text because this
// toolchain cannot build it (see README "Not checked or not lowered"). `qz` does not read this file.
// Unit, phase and threshold values are placeholders, not tuned for any rocket.
task flight(f: Latest<Fix>) {
    state phase: u8 = 0;                                    // pad 0, boost 1, coast 2, apogee 3, descent 4, landed 5
    state ticks: u16 = 0;                                   // ticks since burnout, counted in coast only
    let x = f.get() orelse return;
    if phase == 0 { if x.vel_dm_s > 100 { phase = 1; } }
    else if phase == 1 { if x.vel_dm_s < 100 { phase = 2; ticks = 0; } }
    else if phase == 2 { ticks = (ticks + 1).to(u16, .sat); if ticks > 3000 { if x.vel_dm_s < 0 { phase = 3; } } }
}
run flight(fix) every 1ms deadline 1ms budget 200us;
// The pyro and bus parts the design needs (spec forms; each refused by qz):
//   let sq_a = board.pyro_a.one_shot();                    // quartzite 19.4
//   let baro_a = board.i2c1.part(bmp390, at: 0x76, ..);    // quartzite 12.3
//   let uart = board.usart2.claim(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa2, rx: board.pa3);
//   event launch; event apogee; mode pad entry case pm.run { on .launch -> flight; }
//   mode flight case pm.run { arms [sq_a, sq_b]; on .landed -> pad; }
