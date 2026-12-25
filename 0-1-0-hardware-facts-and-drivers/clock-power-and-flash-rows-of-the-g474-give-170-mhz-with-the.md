+++
id = "01MAP5WG9NFPGND2G2XJGP4JN2"
title = "Clock, power and flash rows of the G474 give 170 MHz with the tolerance of the inner oscillator"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:07Z"
updated = "2026-12-25T08:43:07Z"
idempotency_key = "plan-1-0-H-031"
aliases = ["plan H-031"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[links]]
kind = "blocked-by"
target = "01MAP5WFZ2F6KD06ZWNNTG934S"

[[acceptance]]
text = "The row for 170 MHz says that it starts from HSI16 and has its tolerance over 0 to 85 degC; RCC, PWR and FLASH_ACR have all fields of each register that is driven, with reset value and section; the file states the bytes of a flash line and its waits at each clock, the selectors of the kernel clocks, and start and lock times as limits."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b; B-Q3.

Red test: quartzite-front::facts::the_170_mhz_row_has_the_tolerance_of_its_source.

RM0440 Rev 9 chapters 3.3.3, 3.7.1, 6 and 7; DS12288 Rev 6 tables of HSI16, LSI and PLL. The 49 MHz of the converter in the fixture is invented. ~C21BZGM (B-092) reads the flash line. HSI16 has to stay on where USART or I2C uses it.
