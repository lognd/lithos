# Cuprite conformance corpus: defects

Status: current

Cards that cannot be run as written. Source:
`docs/spec/cuprite/cards/CARDS.md`, transcribed without repair. No
toolchain has run this corpus; `at` positions and message substrings were
checked by reading them against the sources and the templates of 7.18.

## Every case

- D1. No case has a manifest that `lithos check` accepts. 13 cases carry the
  `lithos.toml` their card gives, which lacks keys required by
  `docs/spec/lithos/10_tools/10_2_magnetite.md` (missing key: `M00125
  manifest_incomplete`); the rest carry none. 13 with a partial manifest:
  C10001 C50701 C50702 C50901 C51101 C51102 C51701 C51801 C53106 C53305
  C53401 C53404 C53602
- D2. `_fixtures/pkgs/lib.fx/` holds only the facet text of CARDS.md: no
  package manifest, `sha256: generated`, and `docs/fx.pdf` is not given.
  CARDS.md says it is copied into each case's `carries/`; 11.11 says a
  shared fixture is written once and copied by the runner. It is written
  once here.

## Missing fixtures

The spec names these and does not give their text (7.3b "What ships").

- D3. Facet `drv8323rs`, 38 cases:
  C52601 C53107 C53704 C53705 C53707 C53708 C53711 C53712 C53713 C53714
  C53715 C53716 C53717 C53718 C53719 C53722 C53723 C53724 C53725 C53726
  C53727 C53801 C53802 C53803 C53804 C53805 C53806 C53808 C53810 C53811
  C53812 C53813 C53814 C53815 C53901 C53903 C53905 C53906
- D4. Facet `fet_40v_2m5` (only an excerpt in 7.3b), 39 cases:
  C52501 C52601 C53107 C53704 C53705 C53707 C53708 C53711 C53712 C53713
  C53714 C53715 C53716 C53717 C53718 C53719 C53722 C53723 C53724 C53725
  C53726 C53727 C53801 C53802 C53803 C53804 C53805 C53806 C53808 C53810
  C53811 C53812 C53813 C53814 C53815 C53901 C53903 C53905 C53906
- D5. Facet `stm32g4`, 39 cases:
  C52501 C52601 C53107 C53704 C53705 C53707 C53708 C53711 C53712 C53713
  C53714 C53715 C53716 C53717 C53718 C53719 C53722 C53723 C53724 C53725
  C53726 C53727 C53801 C53802 C53803 C53804 C53805 C53806 C53808 C53810
  C53811 C53812 C53813 C53814 C53815 C53901 C53903 C53905 C53906
- D6. Facets `drv8323` (C53704), `drv8323rh` (C52501) and
  `fet_40v_onepoint` (C53726).
- D7. Packages `lib.generic.led_green_0603` and `lib.generic.hdr_2p`
  (C53603, C53604, C53605): 7.3b gives facet text but abbreviates the
  document hash and gives no package manifest.
- D8. KiCad files: `blink.kicad_pcb` and `blink_led_reversed.kicad_pcb`
  (C53603), `blink_edge_25mm.kicad_pcb` (C53604) and
  `unsupported/blink_v20261031.kicad_pcb` (C53605).
- D9. C53728, C53729, C53730: the cards edit the `esc_a` fixture
  workspace. The 7.19 listing is an excerpt and the module
  `esc_a_support` is not written, so these have `expect.toml` and
  `card.md` only.

## Single cards

- D10. C50302 contradicts 7.5 E3. The card refuses two pull-ups and expects
  "pull paths" and "exactly one pull"; E3 requires at least one pull path,
  and the 7.18 template only says "has no pull path". The refuse case
  should not be refused under 7.5.
- D11. C53603, C53604, C53605 build the board from the 7.19 blink listing
  as the cards describe. Their `at = src/board.cup:1:1` falls on a `use`
  line, not the `board` block. C53604 does not state where the added
  `mech` line goes.

## Stubs

- D12. C53603 `__reference`, `__duplicate` and `__not_fitted` are
  `status = "stub"`: `expect.toml` and `card.md` only.

## Stanzas not built here

- D13. Ten CARDS.md stanzas name another product as emitter, so 11.11 puts
  them outside `conformance/cuprite/`: under `conformance/quartzite/`,
  C53701, C53702, C53703, C53706, C53807 (each `__cuprite`), C53709,
  C53710, C53720, C53721; under `conformance/fluorite/`, C53904.
