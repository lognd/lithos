+++
id = "01MAHCXA8SZ9GQSYV952HAE5H0"
title = "CG-L910 i2c_target addr+strap weights, C53125 emitter (N14-L909, N14-L910)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-23T12:09:42Z"
updated = "2026-12-25T06:48:14Z"
scope = ["conformance/cuprite/C51001_bus_conflict/card.md", "conformance/cuprite/C51001_bus_conflict__weighted_straps/accept/src/board.cup", "conformance/cuprite/C51001_bus_conflict__weighted_straps/card.md", "conformance/cuprite/C51001_bus_conflict__weighted_straps/expect.toml", "conformance/cuprite/C51001_bus_conflict__weighted_straps/refuse/src/board.cup", "conformance/cuprite/C53125_facet_value_out_of_range__i2c_addr/card.md", "conformance/cuprite/C53125_facet_value_out_of_range__i2c_addr/expect.toml", "conformance/cuprite/R10201_syntax_unexpected__i2c_addr_string/card.md", "conformance/cuprite/R10201_syntax_unexpected__i2c_addr_string/expect.toml", "conformance/cuprite/_fixtures/pkgs/lib.bosch/facets.cupp", "conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp", "crates/cuprite/cuprite-board/src/e16.rs", "crates/cuprite/cuprite-board/src/i2c_addr.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/spi_mode.rs", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/tests/i2c_target.rs", "crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-front/src/lib.rs", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/cuprite/7_18_diagnostics.md", "docs/spec/cuprite/7_3b_facet_files.md", "docs/spec/cuprite/7_5_erc_obligations.md", "docs/spec/cuprite/7_6_interface_protos.md", "docs/spec/cuprite/cards/CARDS.md", "docs/spec/lithos/registry/RENUMBER.md", "examples/apogee_fc/pkgs/lib.avionics/facets.cupp", "examples/blinky/pkgs/lib.bosch/facets.cupp", "examples/grow_node/pkgs/lib.grow/facets.cupp", "examples/hello/pkgs/lib.bosch/facets.cupp", "examples/quad_fc/pkgs/lib.fc/facets.cupp"]

[[acceptance]]
text = "i2c_target { addr, strap { pin: weight } } is read; string addr / list strap is R10201 syntax_unexpected; addr or reachable address above 0x7F or weight below 1 is C53125 facet_value_out_of_range; E10 C51001 bus_conflict uses weighted addresses; cases C51001__weighted_straps, __weighted_straps_accept, C53125__i2c_addr, R10201__i2c_addr_string pass"
bound = true
+++
