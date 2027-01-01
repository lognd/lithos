# 40.10 Interactions

Status: current

- **Units and quantities (7, 14.2).** Every entry carries the Hart unit; the angle exponent makes `rad` against `deg` and electrical against mechanical angle a type error in `f`; `d_dt` adds `/s` once; a log-view or absolute-temperature row differentiates in its linear or delta unit.
- **LTI (34).** A derived plant is an `ss` with provenance; the 34.4 certificates take it unchanged, using `A` exactly on the exact path, and `valid` and `residual` enter item 8 and 40.7. The `linearize` of 34.0 is this section, and 34.5 uses `std.control.linearize(..)`.
- **Shared state, timing, outcomes, typestate.** None: the plant is a compile-time value, so no shared object, context, RTA row or handle is involved; the delay and jitter of item 7 use the RTA as before; `linearize` has the empty error set (23.1). **Statistical posture (11.1):** `statistical` uses the one-sided kink mode of the shared dual and `linearize` never does; the posture stays optional.
- **Waivers (27.4)** are standalone and listed by ID; **policy (27.5)** gains two entries.

---
