# A13. `G70302 trip_reset_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A13. `G70302 trip_reset_missing``.

- Bug class: A wound-up integrator or stale duty applied on re-enable after a heartbeat trip.
- Evidence: (no mined commit; rule from 6.11.1.5 and CANON K37).
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module loop1(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    model { state integ: fixed<i20, frac: 12> = 0 sat(-4.0, 4.0); action step when pwm.valley and regs.enable == .enabled and not wd.trip { } }   // ..; no reset_on wd.trip, no hold
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: integ.to(fixed<u16, frac: 16>, .sat, .trunc), kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Fixtures: as `G70306 enable_field_missing`.
- Expected: `G70302 trip_reset_missing`, layer galena stage 7 (safe-off, trip reset cone), emitter `galena`, at `src/main.gln:7:13`; the refuse run also emits `G70303 state_runs_while_off` for `integ` (allowed), and the accept source applies both fix-its (`reset_on` for `G70302 trip_reset_missing`, the `hold` action for `G70303 state_runs_while_off`).
- Correct galena (`accept/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
use std.Enable;
module loop1(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { enable: Enable rw = .disabled commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: regs.enable.wr and regs.enable.wr.data == .enabled);
    model { state integ: fixed<i20, frac: 12> = 0 reset_on [wd.trip] sat(-4.0, 4.0); action hold when wd.trip or regs.enable != .enabled { integ = 0.0; } action step when pwm.valley and regs.enable == .enabled and not wd.trip { } }   // ..
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: integ.to(fixed<u16, frac: 16>, .sat, .trunc), kill: wd.trip, enable: regs.enable == .enabled);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Why better: After a trip the integrator keeps its pre-trip value, which the first post-enable period applies; resetting every register in the duty cone on the trip, and holding every cone `state` at its reset value while the bridge is off (`G70303 state_runs_while_off`), makes this card's first post-enable duty a fresh one (what neither code checks: 6.11.1.5).
