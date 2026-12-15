# G70301 `safe_off_unproved`, cause `off_check_refuted`

Status: stub

Case of `G70301` (lithos 11.11 directory rule 3), decisions GA-62 and GA-63 (D33, D34, ticket ~ZDBBA96). The off-proof `outputs == off_level while (kill or not enable or in reset)` is `refuted(<witness>)`: logic between the bridge output and the pin (6.10). Primary span: the `std.half_bridge` instance; witness field `cause` is `off_check_refuted`.

Refusing source (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: uq<0,16> rw commit at pwm.valley reset_on wd.trip;
                         enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: regs.enable == .enabled);
    gates = (br.lo.as_bits() ++ br.hi.as_bits()) | regs.duty[1:0];
}
```

Expected: `G70301 safe_off_unproved` cause `off_check_refuted` at the `inst br` line (`src/main.gln:8:5`).

Accepted source (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: uq<0,16> rw commit at pwm.valley reset_on wd.trip;
                         enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```

Fixture: the A12 fixtures; the refusal needs the off-proof checker (a model checker run), so the case stays a stub until one exists. The refusing line is a sketch of a path that lets the duty bits drive a gate pin in the off state.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the check writes the pair; `at` is the line and column of the token the sketch names. Nothing was run: no galena compiler exists yet.
