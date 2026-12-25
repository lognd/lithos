# A18. `C53808 panic_path_unproved`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A18. `C53808 panic_path_unproved``.

- Bug class: A fabric-only bridge controller that no `watchdog` line guards is released.
- Evidence: (no mined commit; rule from 6.11.1.2 and CANON K37).
- Naive galena (`refuse/src/main.gln`):
```galena
module bridge(bus: Apb3, gates: out bits<2>) on sys side controller {   // no `{ role: .heartbeat }` port: no counter
    impl { gates = 0b01; }                       // hand PWM, `gates` bound to no gate net
}
// lithos release esc_f
```
- Fixtures: cuprite board with no MCU pin on a heartbeat net (row 2 not due); the accept board has one (row 2 due); both carry the CU-B2 rows of A12 (row 2 in `accept/` only), and `accept/carries/carries.toml` holds the row-2 `proofs` record of A12, and in `refuse/` `gates` is bound to no gate net of the board (as A19's refuse), so 6.11's module check prints no `G70301 safe_off_unproved` there and the refuse run prints `C53808 panic_path_unproved` alone, galena recording `unproved: no_watchdog_line` for the unit row 1's `proved_by` names (`galena:bridge`).
- Expected: `C53808 panic_path_unproved`, layer kernel ledger join; galena records `unproved: no_watchdog_line`, emitter `kernel(ledger_join)`, at `src/main.gln:1:8`.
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
// lithos release esc_f
```
- Why better: A bridge with no independent liveness check cannot release in v0; the fabric-internal mechanism is a v0.5 cut, not a silent pass.
