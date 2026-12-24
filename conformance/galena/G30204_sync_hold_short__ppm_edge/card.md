# `G30204 sync_hold_short` -- hold written one cycle short at the ppm edge

Status: current; red until the compiler checks it.

- Rule: 200 MHz into 100 MHz gives k_hold 3 at 0 ppm and 4 once the board oscillator tolerance lifts T_dst.hi / T_src.lo past 2 (6.7, ppm paragraph). `min_hold: 3cycles` is proved only at nominal and is refused; `4cycles` is accepted and exported as an obligation.
- Refuse (`refuse/src/main.gln`):
```galena
module m(go: bool, o: out bool at sys) on cap { state flag: bool = false; flag = go and not flag;
    let f = ff_sync#(stages: 2, dst: sys)(flag, init: false, reset: dst, min_hold: 3cycles);
    o = f;
}
```
- Accept (`accept/src/main.gln`):
```galena
module m(go: bool, o: out bool at sys) on cap { state flag: bool = false; flag = go and not flag;
    let f = ff_sync#(stages: 2, dst: sys)(flag, init: false, reset: dst, min_hold: 4cycles);
    o = f;
}
```
