Status: current; stub (the reader is `lithos check`, a separate ticket; decisions N14-L900, N14-L916)

Rule: E11 (7.5, decision N14-L916): a carried port with no `io_standard` is `unproved: missing_fact led0.io_standard` in `lithos check`, never proved and never `C51102 io_standard_illegal`.

Expected: the board is accepted with that unproved line; the reader lands with the carry join.
