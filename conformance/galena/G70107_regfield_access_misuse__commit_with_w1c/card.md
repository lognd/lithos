# `G70107 regfield_access_misuse` -- `commit at` on a w1c field

Status: current; red until the compiler checks it.

- Rule: `commit at` combined with `w1c`, `rc` or `strobe` is refused (6.8).
- Refuse (`refuse/src/main.gln`):
```galena
module tx(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { st: bool w1c commit at start; }   // commit and w1c do not combine
    q = regs.st.value;
}
```
- Accept (`accept/src/main.gln`):
```galena
module tx(bus: Apb3, q: out bool) on sys {
    regmap regs on bus { st: bool w1c; }
    q = regs.st.value;
}
```
