# `G22305 debounce_time_nonpositive`

Status: current; red until the compiler checks it; `G22305 debounce_time_nonpositive` is not yet a CODES.md row (RF registers it).

- Rule: `t` must be a positive time: `debounce(0ms)` or a negative `t` is `G22305 debounce_time_nonpositive` (6.3 `state` row, decision N14-L701).
- Refuse (`refuse/src/main.gln`):
```galena
module deb(btn: bool, q: out bool) on sys {
    state b: bool debounce(0ms) = false;
    b = btn;
    q = b;
}
```
- Accept (`accept/src/main.gln`):
```galena
module deb(btn: bool, q: out bool) on sys {
    state b: bool debounce(20ms) = false;
    b = btn;
    q = b;
}
```
- Expected: `G22305 debounce_time_nonpositive` at `src/main.gln:2:28`, emitter `galena`, stage 2.
