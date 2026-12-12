# hematite conformance corpus: defects

Status: current

Gaps found while transcribing [hematite cards](../../docs/spec/hematite/cards/CARDS.md) into this directory (layout: [lithos 11.11](../../docs/spec/lithos/11_testing/11_11_conformance_suite.md)). Nothing was run: no compiler exists yet. Nothing below was filled by guessing.

## Manifest

RESOLVED by N14-L175 (lithos 11.11 Case manifest): the runner writes the case manifest and merges the keys a printed `lithos.toml` writes, so the two-line manifests below are compatible with it (ticket CB4ZWRM). Was: the cards print no `lithos.toml`. Each runnable case carries the two-line form the cuprite cards use (`edition = "0.1"`, `[<product>] version`). It lacks the `[workspace]`, `[toolchain]` and `[policy]` keys that [10.2](../../docs/spec/lithos/10_tools/10_2_magnetite.md) requires (`M00125 manifest_incomplete`), so either the runner supplies them or every case needs them added. No case has a `lithos.lock`.

## Fixture packages are prose only (60 cases use them)

`shop.example.materials`, `shop.example.process`, `std.tol.iso`, `std.fasteners` and `std.bearings` are described at the head of the cards but no package files or lock entries are printed, so `_fixtures/` is empty.

- `H10001_construct_outside_tier`
- `H50101_tolerance_missing`
- `H50201_tolerancing_missing`
- `H50202_form_unbounded_independency`
- `H50301_allowable_without_basis`
- `H50302_allowable_temperature_unset`
- `H50401_tolerance_class_case`
- `H50402_tol_table_missing`
- `H50501_condition_vs_heat_input`
- `H50601_product_form_mismatch`
- `H50701_fit_without_temperature`
- `H50702_isothermal_over_heat_path`
- `H50801_datum_unbound`
- `H50901_step_units_mismatch`
- `H51001_fea_unbalanced`
- `H51002_fea_convergence_missing`
- `H51101_fea_in_proof`
- `H51201_allocation_stale`
- `H51301_factor_without_source`
- `H51401_fatigue_modifier_missing`
- `H51501_vector_without_frame`
- `H51502_position_without_drf`
- `H51503_part_root_frames_mixed`
- `H51701_out_of_plane_unmodelled`
- `H51801_datum_cycle`
- `H51802_datum_overconstrained`
- `H51803_datum_underlocated`
- `H51901_blend_absent`
- `H51902_body_face_ambiguous`
- `H51903_as_made_differs`
- `H51904_kernel_tolerance_coarser_than_claim`
- `H52001_mate_paths_missing`
- `H52002_stack_path_ambiguous`
- `H52003_stack_path_absent`
- `H52004_chain_disagrees_with_graph`
- `H52005_contact_incomplete`
- `H52006_mate_not_in_system`
- `H52007_engagement_short`
- `H52008_fit_class_from_facet`
- `H52009_connector_datum_missing`
- `H52010_engagement_bottoms`
- `H52011_conduct_footprint_exceeds_contact`
- `H52012_heat_path_skips_board`
- `H52013_engagement_min_missing`
- `H52014_heat_path_end_unnamed`
- `H52015_contact_area_exceeds_face`
- `H52016_fastened_hole_missing`
- `H52017_fastened_hole_off_axis`
- `H52101_process_cannot_hold`
- `H52102_below_min_wall`
- `H52103_below_min_hole`
- `H52104_bend_below_min`
- `H52105_draft_missing`
- `H52201_cutout_misaligned`
- `H52202_access_blocked`
- `H52203_route_bend_below_min`
- `H52204_route_through_keepout_missing`
- `H52301_uninspectable`
- `H52302_instrument_uncalibrated`
- `H52402_part_temp_unproved`

## Unrunnable: build recipe instead of sources

- `H52501_characteristics_uncited`, `H52502_characteristics_stale`: the refuse and accept workspaces are prose over section 15.0, and need a lock line and PDF documents built from hashes only the tool can print. Only `expect.toml` and `card.md` exist.
- The further stub cases listed in those two cards have no stanza and no directory.

## Unrunnable: report cases (8)

`walkway_splice`, `washer_engagement`, `pin_wear`, `section_15_examples`, `lid_bracket`, `instances`, `mount_pattern`, `column_not_shown`: section 3 of the cards gives neither sources as files nor the exact `expect_report.txt` rows. No `reports/` directory was created.

## Codes without a case

- `H50403 tolerance_class_shadowed`: CODES.md names `conformance/hematite/H50403_tolerance_class_shadowed/`; no card holds it. 11.11 wants a generated stub, and `tools/case_stub.py` does not exist yet.
- `H52401 part_temp_refuted` is held by the fluorite suite, as its card says.

## Weak checks

`message_contains` values are mostly the filled-in placeholders of the CODES.md templates, so they could not be checked against CODES.md; only literal template text is checkable before a compiler exists. `at` positions were checked to fall inside the named file.

## Stub

`H51601_material_row_split` is `status = "stub"` (decision N14-H39: v0.5, no fluorite v0 carry records a material row): `expect.toml` is the card stanza and `refuse/` and `accept/` were removed (ticket CB4ZWRM).
