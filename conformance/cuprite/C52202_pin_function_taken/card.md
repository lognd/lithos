Status: current

Rule: Facet rule (7.3, `af`): two pins claiming one peripheral signal, or one pin claiming two functions, is refused; fixture `fx_mcu_af` lists `pb7: [i2c1.sda, gpio.out]`.

Refused, `C52202 pin_function_taken`: `net n2: push_pull { u2.pb7 as i2c1.sda, c.i }` (src/board.cup)

Fix: `net n2: push_pull { u2.pb7 as gpio.out, c.i }` (src/board.cup)
