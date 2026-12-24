### R25104 intermediate_over_budget
Status: current

Rule: under `budget { width: 32bit }` the 33-bit intermediate `1 << ncols` is refused; `u32.low_bits(ncols)` has no wide intermediate (quartzite 3.1 shifts; 3.2 card).

Refusing source (`refuse/src/main.qz`):
```quartzite
budget { width: 32bit }
fn mask(ncols: int<1..=32>) -> u32 { let m: u32 = (1 << ncols) - 1; return m; }
```
Expected: `R25104 intermediate_over_budget` at `src/main.qz:2:52`.

Accepted source (`accept/src/main.qz`):
```quartzite
budget { width: 32bit }
fn mask(ncols: int<1..=32>) -> u32 { let m = u32.low_bits(ncols); return m; }
```
