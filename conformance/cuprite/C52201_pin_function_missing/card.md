Status: current

Rule: Facet rule (7.3, `af`): `<pin> as <function>` must be a row of the part's `af` table; fixture `fx_mcu_af` lists `pb9: [i2c1.sda, tim4.ch4, can1.tx]` and `pa7: [spi1.mosi]`.

Refused, `C52201 pin_function_missing`: `net n: push_pull { u2.pb9 as spi1.mosi, b.i }` (src/board.cup); `unused { u2.pa7, u2.pb7 }: nc;` (src/board.cup)

Fix: `net n: push_pull { u2.pa7 as spi1.mosi, b.i }` (src/board.cup); `unused { u2.pb9, u2.pb7 }: nc;` (src/board.cup)
