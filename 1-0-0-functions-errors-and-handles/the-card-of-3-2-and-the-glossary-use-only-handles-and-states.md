+++
id = "01MAP561MF5ZESC7K47T2N7TMQ"
title = "The card of 3.2 and the glossary use only handles and states that exist"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:51Z"
updated = "2026-12-25T08:30:51Z"
idempotency_key = "plan-1-0-E-224"
aliases = ["plan E-224"]
labels = ["1.0", "area-e"]
scope = ["docs/spec/quartzite/01_core_language/s03_basic_types_void_noreturn_integers/03_3_2_cards/00_3_2_cards.md", "docs/spec/GLOSSARY.md"]

[[links]]
kind = "blocked-by"
target = "01MAP520XQQ3GRZ2RH0BM74W1W"

[[acceptance]]
text = "The card starts its transfer as 19.1a does, with `wait` and `finish` over a static buffer, and the entry `typestate` of the glossary names `Flash[Locked]` and `Transfer[Running]`."
bound = false
+++

Part of: The pages, the cases and the tier codes of this area say only what 1.0 does.

Rules: 3.2; glossary.

Red test: tools/gates.py, with a list of the handles and states of 19.1a that fails on `Rail[Off]`.

Defects 64 and 96. The card writes `dma.start(chunk);` and drops the transfer (line 134). The glossary names `Rail[Off]`, `I2c[Ready]` and `Lent` (line 1451).
