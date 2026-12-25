# A12. `G70306 enable_field_missing`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A12. `G70306 enable_field_missing``.

- Bug class: A power-stage output with no proved off state (no `enable` field reset by the watchdog trip).
- Evidence: [A] stnolting/neorv32@7645363 (a disabled channel drove `'0'` regardless of polarity, so an active-low output was asserted while "disabled").
- Naive galena (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.power_modes as modes;
module bridge(bus: Apb3, hb: bool at async(hb) { role: .heartbeat }, gates: out bits<2>) on sys side controller {
    regmap regs on bus { duty: fixed<u16, frac: 16> rw commit at pwm.valley reset_on wd.trip; }
    inst pwm = std.carrier#(mode: modes.drive)();
    inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: hb, clear: false);
    inst br = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: regs.duty, kill: wd.trip, enable: true);
    gates = br.lo.as_bits() ++ br.hi.as_bits();
}
```
- Fixtures: the fabric fixture; cuprite board with gate nets `off: low`, the `hb` net pulled low, an MCU pin on the `hb` net (row 2 due), cuprite `esc_f` CU-B2 rows (`t_bridge_off_max` 8 ms, `t_hb_max` 2.1 ms, `t_hb_hold_off` 20 ms), and `power_modes` `drive(f_pwm: 20kHz, align: .center)`; `refuse/carries/carries.toml` and `accept/carries/carries.toml` each hold `proofs = [{ id = "quartzite:esc_f.watchdog.proof.heartbeat_ceases.heartbeat", proves = "cuprite:esc_f.heartbeat", outcome = "proved" }]` (row 2's prover is not in the workspace, lithos 11.11); row 1's `proved_by` names the case's own galena unit (`galena:bridge`; `galena:loop1` in A13).
- Expected: `G70306 enable_field_missing`, layer galena stage 7 (safe-off, CANON K37), emitter `galena`, at `src/main.gln:6:113`.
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
- Why better: Duty 0 is not an off state; an `enable` that resets to `.disabled` and is returned there by the trip gives one proved off condition for reset, disable and heartbeat loss.
