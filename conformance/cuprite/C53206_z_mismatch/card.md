Status: current

Rule: Mate check (7.2): the impedance bands on the two sides of a mate overlap; a 75 ohm input meets a 50 ohm source.

Refused, `C53206 z_mismatch`: `port rf_in: Signal.in on fx_sma.plug(2) { kind: .rf, z_in: 70ohm..=80ohm @ 1MHz..=1GHz, transient: none(because: "bench supply, case fixture") }` (src/board.cup)

Fix: `port rf_in: Signal.in on fx_sma.plug(2) { kind: .rf, z_in: 45ohm..=55ohm @ 1MHz..=1GHz, transient: none(because: "bench supply, case fixture") }` (src/board.cup)
