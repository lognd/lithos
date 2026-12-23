Status: current; stub (a facet file is not a per-case source; the reader test is `spi_mode_fraction_is_r10201` in crates/cuprite/cuprite-board/tests/spi_mode.rs)

Rule: `spi.mode` is an integer or a list of integers (7.3b, decision N14-L921). `mode: 1.5` is a syntax error, `R10201 syntax_unexpected`; an integer outside 0..=3 is `C53125 facet_value_out_of_range`.

Expected: see the rule.
