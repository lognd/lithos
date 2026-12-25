+++
id = "01MAH24SAE4HF7GGVZZTQZGAH6"
title = "CG-L921 SPI mode per target (N14-L921)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAJB7YH9ZP964FEN2BM20"
reporter = "logandapp"
created = "2026-12-23T09:01:32Z"
updated = "2026-12-25T06:48:07Z"
scope = ["conformance/cuprite/C51003_bus_mode_mismatch/accept/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch/card.md", "conformance/cuprite/C51003_bus_mode_mismatch/expect.toml", "conformance/cuprite/C51003_bus_mode_mismatch/refuse/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch__controller_no_mode/accept/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch__controller_no_mode/card.md", "conformance/cuprite/C51003_bus_mode_mismatch__controller_no_mode/expect.toml", "conformance/cuprite/C51003_bus_mode_mismatch__controller_no_mode/refuse/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch__distinct_cs/accept/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch__distinct_cs/card.md", "conformance/cuprite/C51003_bus_mode_mismatch__distinct_cs/expect.toml", "conformance/cuprite/C51003_bus_mode_mismatch__distinct_cs/refuse/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch__mode_list_common/accept/src/board.cup", "conformance/cuprite/C51003_bus_mode_mismatch__mode_list_common/card.md", "conformance/cuprite/C51003_bus_mode_mismatch__mode_list_common/expect.toml", "conformance/cuprite/C51003_bus_mode_mismatch__mode_list_common/refuse/src/board.cup", "conformance/cuprite/R10201_syntax_unexpected__spi_mode_fraction/card.md", "conformance/cuprite/R10201_syntax_unexpected__spi_mode_fraction/expect.toml", "conformance/cuprite/_fixtures/pkgs/lib.fx/facets.cupp", "crates/cuprite/cuprite-board/src/erc.rs", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/spi_mode.rs", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/tests/spi_mode.rs", "crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-front/src/lib.rs", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "docs/spec/cuprite/7_18_diagnostics.md", "docs/spec/cuprite/7_3b_facet_files.md", "docs/spec/cuprite/7_5_erc_obligations.md"]

[[acceptance]]
text = "C51003 bus_mode_mismatch refuses two SPI targets on one select net with no common spi.mode; distinct selects set join:E10_spi_mode; missing spi.mode and spi.cs are unproved missing_fact; mode outside 0..=3 is C53125; both existing C51003 cases invert; DECISIONS row N14-L921"
bound = true
+++
