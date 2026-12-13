Status: current

Rule: E5 (7.3 `ratings`, decision N14-C87): a pin row is read against the part's `v_ref`, its one ground pin, never "relative to its own rail" (which would make a supply pin read 0 V on any rail); the 1.8 V core pin on a 3.3 V rail leaves its `-0.3V..=2.1V` `abs_max` row.

Refused, `C50501 pin_voltage`: `rail vcore from j1.vin { u1.vcore }` (src/board.cup)

Fix: `port j1: Power.dc.in { v_oc: 1.75Vdc..=1.85Vdc, i: 0mA..=100mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup)
