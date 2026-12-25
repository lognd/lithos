+++
id = "01MAP5WHV6VPRRCT9KD4RYCP9X"
title = "The pins of the G474 have their alternate functions from the data sheet, for both packages"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:09Z"
updated = "2026-12-25T08:43:09Z"
idempotency_key = "plan-1-0-H-032"
aliases = ["plan H-032"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[links]]
kind = "blocked-by"
target = "01MAP5WEPQAK2Y1TJKKMB3SA7V"

[[acceptance]]
text = "For the 48 and the 64 pin package the part file lists each pin with port, bit and every alternate function of a block that std drives, by Table 13 of DS12288; the GPIO block has all its registers; 20 pins drawn at random agree with a second reading; a pin that a package lacks is refused where a board binds it."
bound = false
+++

Part of: The numbers of the STM32G474 that the first boards and the motor read come from its documents.

Rules: 16.1b; 5.1.

Red test: quartzite-front::facts::each_pin_has_its_functions_by_package.

DS12288 Rev 6 chapter 4, RM0440 chapter 9. The boards use functions that do not exist: tim1.ch1 to ch4 on pb4 pb5 pb0 pb1 and tim3.ch1 on pa8 (quad_fc), pc5 on 48 pins (bldc_esc). Tell the workers of ~7FNTQG9 (U-191) and ~0CREYX6 (U-214) to ~H78TE25 (U-217).
