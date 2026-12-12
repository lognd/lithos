# A99. `G20501 port_unbound`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A99. `G20501 port_unbound``.

- Rule: every input port of an `inst` is bound by name (6.3). Refuse (`refuse/src/main.gln`): `inst wd = std.heartbeat_watchdog#(t_wd: 400_000, idle_level: .low)(beat: board.hb);` (no `clear:`). Accept: add `clear: false`.
