+++
id = "01MAP5WFB89ZAQE2EZH9BJPWWA"
title = "The USART rows of the G474 cover both directions, both queues and each error flag"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:06Z"
updated = "2026-12-25T08:43:06Z"
idempotency_key = "plan-1-0-H-034"
aliases = ["plan H-034"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "CR1 to CR3, BRR, RTOR, RQR, ISR, ICR, RDR, TDR and PRESC have all fields with access kind, reset value and section; USART1 to USART3, UART4 and UART5 name gate, kernel clock, vector and pin functions; each flag names the field that clears it."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b.

Red test: quartzite-front::facts::each_usart_flag_names_what_clears_it.

RM0440 chapter 40 and Table 100. ISR has two layouts, with the queues on and off: take the one with FIFOEN. The clear bits stand in ICR, a register of its own, so ISR is `ro`. hello uses usart2 on pa2 and pa3 (D-Q6).
