Status: current

Rule: Peripheral pull (7.3 `af`, 7.3a `member_ref`, decision N14-C81): `pull(up)` / `pull(down)` is legal on a member bound to an input-capable `af` row; on `gpio.out`, `gpio.od` or `analog` it is `C52201 pin_function_missing`. Fixture `fx_mcu_af` lists `pb7: [i2c1.sda, gpio.out]`.

Refused, `C52201 pin_function_missing`: `net n: push_pull { u2.pb7 as gpio.out pull(up), b.i }` (src/board.cup)

Fix: `net n: push_pull { u2.pb7 as gpio.out, b.i }` (src/board.cup)
