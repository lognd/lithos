Status: current

Rule: E19: every step of the bring-up plan has an observe or report channel the board exposes (LED, UART, SWO); a step that observes `board.led` needs an LED on that net.

Refused, `C51901 step_unobservable`: `unused { r_led.p2 }: nc;` (src/board.cup)

Fix: `part d1: fx_led;` (src/board.cup); `net led_a: analog { r_led.p2, d1.a }` (src/board.cup); `ref gnd: ground { d1.k }` (src/board.cup); `testpoint tp_gnd: Probe { net: gnd, class: .pogo, side: .bottom }` (src/board.cup)
