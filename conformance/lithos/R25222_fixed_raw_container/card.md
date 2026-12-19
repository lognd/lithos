R25222 fixed_raw_container
a store or cast of a bits<k>, integer or byte value into sq<m,n> / uq<m,n> without T.from_bits, or from_bits with k not equal to m+n or the container width
fix: write T.from_bits(x) with the matching width

Status: current. Stub: written before the check is built (the tools do not emit R25222 yet; decision N14-L751)); the sources below are the case to turn into refuse/ and accept/ when the check lands. Nothing here has been run.

Refuse: `let x: sq<3, 12> = raw_u16;` (a store with no `from_bits`), `R25222 fixed_raw_container`.
Accept: `sq<3, 12>.from_bits(b)` with `b: bits<15>` (k = m + n).
Variants to add (refused): `from_bits` with a wrong `k` (`bits<7>`), a 3-byte array (24 bits; arrays enter only at length 1, 2, 4, 8). Accepted: `k` equal to the container width (returns `?T`).
