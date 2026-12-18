# `G70107 regfield_access_misuse` -- write to a reserved `_` field

Status: current; red until the compiler checks it.

- Rule: A write to a reserved `_` field is refused (6.8).
- Refuse (`refuse/src/main.gln`):
```galena
layout Ctl: u8 { en: bool, _: u7 }
module tx(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { ctl: Ctl rw; }
    regs.ctl._ = 1;                           // software-reserved bits are not writable from logic
    q = regs.ctl.en;
}
```
- Accept (`accept/src/main.gln`):
```galena
layout Ctl: u8 { en: bool, _: u7 }
module tx(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { ctl: Ctl rw; }
    q = regs.ctl.en;
}
```
