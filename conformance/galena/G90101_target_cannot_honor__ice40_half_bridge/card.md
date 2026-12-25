# `G90101 target_cannot_honor` -- ice40_half_bridge

Status: current; red until the iCE40 kit check lands (the accept workspace is unvalidated until then).

- Rule: On `galena:kit.lattice.ice40up@0` `std.half_bridge` and every exported dead time are refused, since `t_co_skew_max` is not stated by the kit; a design that needs any of these is `G90101 target_cannot_honor` naming it (6.15 iCE40 kit, Not in `@0`; 6.7 kit table; decision N14-L704).
- Refuse (`refuse/src/main.gln`):
```galena
use cuprite:esc_f@r1.board_netlist as board;     // a board subject always carries its revision (lithos 2.4)
use cuprite:esc_f@r1.power_modes as modes;       // drive(f_pwm, align) for std.carrier
fabric {
    clocks: { sys: { from: kit.hfosc(div: 1), buffer: .global } },   // on-die oscillator (6.15, GA-41)
    reset: { sys_rst: { from: board.btn_rst, sync: sys, stretch: 16cycles } },
    target: lattice.ice40up@0,
}
module leg(duty: fixed<u16, frac: 16>, kill: bool, en: bool, hi: out bool, lo: out bool) on sys {
    inst pwm = std.carrier#(mode: modes.drive)();
    inst ph = std.half_bridge#(carrier: pwm, dead_time: 100ns, off_level: .low)(duty: duty, kill: kill, enable: en);
    hi = ph.hi;
    lo = ph.lo;
}
```
- Accept (`accept/src/main.gln`): the same design on `lattice.ecp5@0` (`t_co_skew_max: 0s ..= 3ns`), clocked from `board.osc` through the PLL.
- Expected: `G90101 target_cannot_honor` at `src/main.gln:10:15` naming `std.half_bridge`, `t_co_skew_max`, `ice40up`, emitter `galena`, stage 9.
- Note: the kit fact is printed `none` in 6.15 today; decision N14-L704 renames it `unstated` (6.7 and 6.15 edit pending), and the refusal never reads it as zero skew.
