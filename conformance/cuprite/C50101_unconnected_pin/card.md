Status: current

Rule: E1: every pin is connected, marked `no_connect`, or covered by an `unused` policy.

Refused, `C50101 unconnected_pin`: `part a: generic.gpio_out;` (src/board.cup)

Fix: `unused { a.o }: nc;` (src/board.cup)
