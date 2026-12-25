+++
id = "01MAH67QKTXFP76QXWT0PG99RG"
title = "E16 per-pin trigger, role none (N14-L919)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-23T10:13:03Z"
updated = "2026-12-25T06:48:10Z"
scope = ["conformance/cuprite/C51601_net_unreachable__class_unread/card.md", "conformance/cuprite/C51601_net_unreachable__one_role_stated_other_unread/card.md", "conformance/cuprite/C51601_net_unreachable__one_role_stated_other_unread/expect.toml", "conformance/cuprite/C51601_net_unreachable__role_none_accept/card.md", "conformance/cuprite/C51601_net_unreachable__role_none_accept/expect.toml", "conformance/cuprite/C51601_net_unreachable__sensor_reset_unread/card.md", "conformance/cuprite/C51601_net_unreachable__sensor_reset_unread/expect.toml", "conformance/cuprite/R10201_syntax_unexpected__role_word/card.md", "conformance/cuprite/R10201_syntax_unexpected__role_word/expect.toml", "crates/cuprite/cuprite-board/src/e16.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/e16.rs", "crates/cuprite/cuprite-front/src/facet.rs", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/cuprite/7_18_diagnostics.md", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/cuprite/7_3b_facet_files.md", "docs/spec/cuprite/7_5_erc_obligations.md"]

[[acceptance]]
text = "A signal input pin with no role, in no af/interfaces/i2c_target/spi/pin_roles entry, on no bus net and no reachable net leaves erc:E16 unproved net_class_unread:<part> once per part; role none accepts; another role word is R10201 syntax_unexpected; decision row N14-L919 and spec synced"
bound = true
+++
