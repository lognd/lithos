# `G90101 target_cannot_honor` -- ice40_exported_dead_time

Status: current; red until the iCE40 kit check lands (the accept workspace is unvalidated until then).

- Rule: On `galena:kit.lattice.ice40up@0` `std.half_bridge` and every exported dead time are refused, since `t_co_skew_max` is not stated by the kit; a design that needs any of these is `G90101 target_cannot_honor` naming it (6.15 iCE40 kit, Not in `@0`; 6.7 kit table; decision N14-L704).
- Refuse (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;     // a board subject always carries its revision (lithos 2.4)
use cuprite:esc_f@r1.power_modes as modes;       // drive(f_pwm, align) for std.carrier
carry interface: Interface role value {          // an authored literal: computed_from [] (CANON K8, K36)
    btn_rst: in bool { io_standard: .lvcmos33, role: .reset } source "reset supervisor output",
    gates: out bits<2> { io_standard: .lvcmos33 } source "bit 0 = leg high, bit 1 = leg low",
} source "leg ICD r1";
fabric {
    clocks: { sys: { from: kit.hfosc(div: 1), buffer: .global } },   // on-die oscillator (6.15, GA-41)
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ice40up@0,
}
module leg(gates: out bits<2>) on sys {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst ph = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: 0.5, kill: false, enable: true);
    gates = ph.lo.as_bits() ++ ph.hi.as_bits();   // pin-bound: exports board.<bridge>.t_dead_ctl (6.10)
}
inst ctl = leg(gates: board.gates) on sys;
```
- Accept (`accept/src/main.gln`): the same design on `lattice.ecp5@0` (`t_co_skew_max: 0s ..= 3ns`), clocked from `board.osc` through the PLL.
- Expected: `G90101 target_cannot_honor` at `src/main.gln:15:5` naming `t_dead_ctl`, `t_co_skew_max`; `G90101 target_cannot_honor` at `src/main.gln:14:15` naming `std.half_bridge`, `t_co_skew_max`, emitter `galena`, stage 9.
- Note: the export of `board.<bridge>.t_dead_ctl` over the two gate outputs is refused in its own right (entry 1); the `std.half_bridge` instance is entry 2.
