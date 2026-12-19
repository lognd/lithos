Q25522 duty3_field_invalid
duty3 constructor field missing, repeated or unknown
fix: write each of a, b, c exactly once

Status: current. Stub: written before the check is built (decision N14-L754).

Refuse: `Duty3(a: x, b: y)` (no `c`), `Duty3(a: x, a: y, b: z, c: w)` (`a` twice), `Duty3(a: x, b: y, c: z, d: w)` (`d` unknown). Accept: `Duty3(c: z, a: x, b: y)` (any source order).
