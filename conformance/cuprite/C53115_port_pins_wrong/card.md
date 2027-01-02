Status: current

Rule: Port pin map (7.2, decision N14-C60): a role binds one position or a list of joined positions; a position a role binds is written by the role only; positions no role binds keep `<connector>.<position>`.

Refused, `C53115 port_pins_wrong`: `rail vbus from usb.vbus { j1.a4b9, ld.vdd }` (src/board.cup)

Fix: `port usb: Usb.C.sink on j1 { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=500mA, transient: none(because: "bench supply, case fixture"), pins { vbus: [a4b9, b4a9], gnd: [a1b12, b1a12, shell], cc1: a5, cc2: b5 } }` (src/board.cup); `rail vbus from usb.vbus { ld.vdd }` (src/board.cup); `unused { j1.a6, j1.a7, j1.a8, j1.b6, j1.b7, j1.b8 }: nc;` (src/board.cup)
