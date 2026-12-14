Status: current

Rule: E1 (7.6, decision N14-C82): every required role of a board port is a member or `no_connect`; a self-powered `Usb.device` that never senses VBUS writes `unused { usb.vbus }: nc;`.

Refused, `C50101 unconnected_pin`: `port usb: Usb.device { v_oc: 4.75Vdc..=5.25Vdc, i: 0mA..=100mA, transient: none(because: "bench host, case fixture") }` (src/board.cup)

Fix: `unused { usb.vbus }: nc;` (src/board.cup)
