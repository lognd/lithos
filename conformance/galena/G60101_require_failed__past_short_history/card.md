# `G60101 require_failed` -- past of a non-bool read before k cycles of history

Status: current; red until the compiler checks it.

- Rule: In the first k cycles after reset a non-bool `past(x, k)` has no value and is refuted with the witness `history shorter than k`; a bool `past` is false there (6.5).
- Refuse (`refuse/src/main.gln`):
```galena
module h(x: u8, q: out bool) on sys {
    rules { always past(x, 1) == x; }          // past of a non-bool in the first cycle after reset has no value
    q = true;
}
```
- Accept (`accept/src/main.gln`):
```galena
module h(x: bool, q: out bool) on sys {
    rules { always past(x, 1) implies past(x, 1); }   // a bool past is false in the first cycle: vacuous
    q = true;
}
```
