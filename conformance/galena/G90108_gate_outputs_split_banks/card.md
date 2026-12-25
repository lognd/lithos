# G90108 `gate_outputs_split_banks` (formerly note `t_co_skew` of `G90101`)

Status: stub

Case of `G90108 gate_outputs_split_banks` (formerly note `t_co_skew` of `G90101 target_cannot_honor`; split by decision GA-66), decisions GA-62 and GA-63 (D33, D34, ticket ~ZDBBA96). The two gate outputs of one bridge sit in different IO banks (or with different `io_standard` or `drive`), so the kit constant `t_co_skew_max` does not hold (6.10, placement group; v0 reaches galena as this note, cuprite 7.21). The galena source is the A12 accept source on both sides; the board differs: the refusing board splits the gate pins over two banks, the accepting board binds them in one bank with one `io_standard` and `drive`.

Refusing source (`refuse/src/main.gln`):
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

Expected: `G90108 gate_outputs_split_banks` at the `gates` output of the bridge module header (`src/main.gln:3:70`).

Accepted source (`accept/src/main.gln`):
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

Fixture: two `esc_f` variants (`@r1` split gate pins; `@r2` one bank), cuprite pin change only; to be written with the board fixtures.

Stub (`status = "stub"` in expect.toml): no workspace yet, so the case is `uncased` and never a pass. The wave that implements the check writes the pair; `at` is the line and column of the token the sketch names. Nothing was run: no galena compiler exists yet.

Checked (ticket ~C0KT9TD): the refusal needs a cuprite board whose gate pins sit in two IO banks, and no `esc_f` board source exists in the corpus (only the rows file and the `carries.toml` proofs record; `esc_a` is another board). The kit board packages carry no gate nets. The case stays a stub until the two `esc_f` board fixtures (`@r1` split, `@r2` one bank, with the ECP5 part, bank and `io_standard` facts) are written under cuprite; cuprite owns the bank refusal in v0.5 (`C51101 bank_rule`, cuprite 7.5 E11), so galena reaches the note only when a split board is passed on.
