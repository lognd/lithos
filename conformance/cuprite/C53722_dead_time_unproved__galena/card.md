# A19. `C53722 dead_time_unproved`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A19. `C53722 dead_time_unproved``.

- Bug class: A bridge driven from fabric whose dead-time row has no proof.
- Evidence: (no mined commit; rule from 6.11.1.3 and CANON K6b).
- Naive galena (`refuse/src/main.gln`):
```galena
module bridge(gates: out bits<2>) on sys side controller {
    impl { gates = 0b01; }                       // hand PWM, no std.half_bridge: no dead_time proof
}
```
- Fixtures: refuse: the cuprite row `cuprite:esc_f.bridge_a.dead_time proved_by galena:bridge`; accept: that row, the `board.drv.driver_config` carry (`DriverConfig@1`) its `named_carries` lists, and the fixtures of `G70301 safe_off_unproved` (A12) with `gates` bound to a gate pair of `bridge_a`, which the fix's carrier, heartbeat port, gate binding and dead-time proof read.
- Expected: `C53722 dead_time_unproved`, layer kernel ledger join on the CANON K6b row, emitter `kernel(ledger_join)`, at `src/main.gln:1:8` (the module header: no field of the refuse workspace binds the row's gate nets).
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: fixed<u16, frac: 16> rw commit at pwm.valley reset_on wd.trip;
                         enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Why better: A row with no `proved` or `refuted(..)` proof is refused at the join, so a hand-written PWM cannot release past an unchecked dead time.
