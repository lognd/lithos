Q51008 reg_reserved_encoding
reserved encoding written
fix: write the accepted form stated in quartzite 17.1

Status: current. Stub: B17.2 calls `umsel: 0b11` on ATmega USART1 reserved, but the datasheet encodes UMSEL1 = 0b11 as Master SPI and 0b10 as reserved (see [DEFECTS_gap3.md](../DEFECTS_gap3.md) item 1); the case waits for the spec fix.
