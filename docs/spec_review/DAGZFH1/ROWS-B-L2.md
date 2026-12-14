# ROWS-B-L2 (ticket ~DAGZFH1, package B-L2)
Status: current

For Wave C. Nothing here was merged into DECISIONS.md, CODES.md, CANON.md, GLOSSARY.md, keywords.tsv, 3.A,
any CARDS.md, conformance/ or board_study/. No gate script ran. `tools/layer_lint.py`, `tools/ascii_check.py`
and `tools/link_check.py` were run on the worktree after the edits (layer lint and ascii clean; 5 missing
anchors, none in a B-L2 file).

Row ids N14-L380..L385 are outside the plan's reserved block: N14-L371 was already in use by another
package (lithos 3.4) when these were written. Renumber on collision.

## 1. Decision rows

| Id | Decision | Reason | Lives in |
|---|---|---|---|
| N14-L356 | Policy has two homes and one order. `[policy]` in the root `lithos.toml` is the workspace ceiling. A file-level `policy { ..std.policy, .. }` exists in all five products, may tighten any key, and may loosen only up to `[policy]` (count: at most; `min_grade`, `min_serials`: not below; list: subset). Past the ceiling: `M00128 policy_exceeds_workspace`. `min_serials` is a policy key only (not in `envelope { }`). No third home. | plan R9; one precedence sentence | lithos 10.2 (`[policy]`), 10.1 (code table), 4.6 (table row, ladder sentence) |
| N14-L357 | One `unproved:` reason table (reason, owner, next step) beside 4.11; products cite the word and the table. r3 reasons listed: `zone_unsupported(<kind>)`, `creepage_unchecked`, `clamp_missing`. | plan B-L2 | lithos 4.11 |
| N14-L358 | Kernel codes with a closed table argument: `R10213 construct_not_in_tier` (prints cut-row id, tier, the row's v0 workaround), `R10214 spelling_retired` (argument = 3.A row), `R20202 import_shadowed`, `R25903 row_without_source` widened to every authored value that needs a `source`. Row-kind absence and refutation print under `R26301 export_unproved` / `R26302 export_refuted_or_undergraded` with the row id. K30 rule 7 becomes "one fix rule per code". | plan decisions 1, 2 | lithos 4.11 |
| N14-L359 | Expiry blocks a release only. `R25904 waiver_expired` is a fixed `report` in plain `check` and non-release builds (the waiver still waives), an error under `--release`. A `--readonly` run with no `--as-of` in a clean checkout whose `HEAD` has an annotated tag reads the tagger date as `--as-of` and prints it. | plan decision 15 (vet_quartzite 7) | lithos 4.6 (Waivers), 4.11 (row), 10.1 (`--as-of`, Dates and expiry) |
| N14-L360 | New verb `lithos fix --decide [--dry-run] [<path>..]`: writes every decision a profile, facet or `std.policy` already ships, as source text; guesses nothing. New form `lithos explain --near <file>:<line>[:<column>]`: at most three candidate codes for a span. | vet_quartzite 9, 10 | lithos 10.1 |
| N14-L361 | Under `#![profile(bringup)]` an absent `runtime` record and absent sensor or take arguments take profile values at grade `sketch` (cause `placeholder`); `--release` refuses them until written. | plan R12 | lithos 10.1 (`fix`), 1.7 (forms table) |
| N14-L362 | `tan`, `atan`, `atan2`, `pow` (non-integer power) are inline elementary members of profile v1, defined on members already pinned, with domain refusals `R25414 operand_outside_domain`. | plan decision 16; math_kernels 9.2 item 3 | lithos 4.7 |
| N14-L363 | "The kernel does not compute in floats" narrowed to "no kernel value is computed in floats"; `F64` readings admitted off every proof path, lint-fenced (rule R-i). New crate `regolith-solve` (contract IC-SOLVE, not yet written). `sim` group gains `regolith-structured`, `regolith-sym`, `regolith-profile`, `regolith-solve`; every `feldspar-*` record gains `regolith-solve`. Simulator steps a nonlinear `Dynamics@1` by fixed-step classical RK4, one step per master tick, error listed as `not modelled`. 10.5 gains the admission rule (law, inline routine, producer) with its contract table. | plan decision 17; math_kernels 9.2 items 1, 2, 7, 8 | lithos 4.2, 10.3, 10.5, 14.1.3, 14.2.1, 14.2.2, 14.2.3, 14.4.3 |
| N14-L364 | `packages/std.control` is the single source quartzite lowers; conformance tests the lowering against the kernel evaluation of the law. `std.math`, `std.linalg`, `std.dsp` get a contract section (what a law is, types, what each holds); their member listings are not written. | math_kernels 9.2 items 4, 10 | lithos 4.12 |
| N14-L370 | Print form `proved grade=assumed [authored]` replaces `proved [assumed: authored]`; outcome, grade and cause are glossed as three things. The 11.11 slice key `cause` keeps its text (`assumed: authored`). | poll P5 | lithos 4.6 (Print form); respelled in 13.9, 14.5, 1.7 |
| N14-L380 | `lithos init --member` writes all three required `[package]` keys (`name`, `version = "0.1.0"`, `products`). | plan section 10 hole, confirmed: 10.2 requires three keys, init wrote one; `examples/*/lithos.toml` members hold `name` only | lithos 10.2, 1.7 |
| N14-L381 | `[package] requires = { "<name>" = "<version>" }`: a package declares the packages its files read. v0 resolves nothing through it; the workspace `[dependencies]` must list each (`M00117 package_version_unresolved`). | plan section 10 hole, confirmed: no key existed | lithos 10.2 |
| N14-L382 | A toolchain accepts its own edition and the one before; else `M00113 toolchain_mismatch`. Tier `"1"` is a cut-table column, not toolchain 1.0. | plan section 10 holes, confirmed unstated. Decided by the editor; owner may overrule | lithos 10.2 (Toolchain), 14.6.1 |
| N14-L383 | **Owner decision (Logan, 2026-12-12, relayed by the coordinator).** Every library linked or copied into anything shipped or generated is MIT-compatible with no added obligation: MIT, MIT OR x, MIT-0, 0BSD, Unlicense. Apache-only, BSD, MPL, LGPL only in test harnesses no shipped binary needs. Consequence: OCCT cannot be linked into or shipped with the product. Tightens N14-L345. | owner's word | lithos 14.7.1, 14.7.3, 14.1.5, 14.8 (IR-24), 10.3, 10.5, 1.6, READMEs |
| N14-L384 | **Owner decision (same).** Generated code (C, HDL, runtime snippets) carries no licence condition; lithos claims nothing over output; anything of ours copied into it is MIT-0. Nothing that requires a notice (newlib and its like) is linked into user firmware. Stated exceptions: Rust runtime (LLVM exception), GCC Runtime Library Exception. | owner's word | lithos 14.7.1, 4.12 |
| N14-L385 | **Owner decision (same).** External tools (vendor compilers, Yosys, nextpnr, ..) are user-installed or downloaded from their publisher, never bundled. Settles the Verilator item of N14-L345. | owner's word | lithos 14.7.1 |
| N14-M230 | "What exists today" on the newcomer path and README first lines: no released toolchain, nothing to install, crates are scaffolds, Lattice ECP5 kits only, no soft CPU before v1, hosts Linux and macOS. | newbie audits B1, 0.1 | spec README, lithos 00_README, 1.7, 1.6, 10.2 (Distribution), 14.6.1 |
| N14-M231 | 1.7 "First three projects" as whole workspaces (tree, manifests, package paths, expected output copied from the product section): LED board (cuprite 7.19), blink (quartzite G.0c), one chip one heatsink (fluorite 8.0). | newbie wish 1 | lithos 1.7 |
| N14-M232 | README "Write something small" links cuprite 7.19, quartzite G.0, hematite 15.0, fluorite 8.0, galena 6.0. | newbie F5 | spec README |

## 2. Codes

| Code | State | Note |
|---|---|---|
| `M00128 policy_exceeds_workspace` | new, exit class 1 | next free after `M00127 flash_port_unsupported`; rows written in 10.1 and 10.2; needs CODES row, card, case |
| `R10213 construct_not_in_tier` | new | next free in R102; retires `Q00001 tier_profile_feature_not_in_tier`, `Q10001 tier_construct_not_in_tier`, `Q20001 tier_type_feature_not_in_tier`, `Q30001 tier_context_feature_not_in_tier`, `Q40001 tier_obligation_not_in_tier` and other products' tier refusals; one case per cut-table row. The 4.11 "Product entries" row for `Q10001 tier_construct_not_in_tier` is left in place for Wave C to retire |
| `R10214 spelling_retired` | new | retires the 57 `spelling_*` codes, `R10318 retired_distribution_word`, `Q10347 watchdog_block_retired`, `Q10349 graph_query_retired`; one case per 3.A row |
| `R20202 import_shadowed` | new | retires `Q26703 import_shadowed`. `H50403 tolerance_class_shadowed` is a different finding; not folded |
| `R25903 row_without_source` | meaning widened, number kept | folds `C53806 supply_event_unsourced`, `H51301 factor_without_source`, `F52502 field_unsourced`, `Q27214 cal_field_unsourced`; product editors confirm each is the same fix rule before retiring |
| `R25904 waiver_expired` | level changed | fixed `report` outside `--release`, error under it |
| `M00117 package_version_unresolved` | trigger added | a `[package] requires` entry the workspace does not list |
| `M00113 toolchain_mismatch` | trigger added | manifest `edition` not accepted |

CANON K30 rule 7, text for Wave C: "One fix rule per code. A code may take an argument from a closed table
(the reason word of an `unproved` outcome, a cut-table row id, a 3.A row id, a row kind) when every value of
the argument has the same fix rule; two findings with different fix rules never share a code."

CANON K17 / K10: `min_serials` is a policy key only; remove it from any `envelope { }` text.

## 3. Retired spellings (3.A)

| Old | New | Row |
|---|---|---|
| print form `proved [assumed: authored]` | `proved grade=assumed [authored]` | N14-L370 (a print form, not source; cards and goldens change) |

## 4. For Wave C-3 (corpus)

- Every golden and card that prints a bracketed grade is respelled (N14-L370); `expect.toml` `cause` values do not change.
- `elementary_vector_01.json` needs cases for `tan`, `atan`, `atan2`, `pow`; the `atan` reduction and series parameters are not pinned yet (T11).
- `examples/*/lithos.toml` member manifests hold `name` only; they need `version` and `products` (N14-L380).
- 14.5.7 now says slice 2 takes the passing variant of fluorite 8.2; its thermal golden lines wait on package B-F.
- `deny.toml` still carries the wide list; narrowing it is owed (not edited, by instruction).

## 5. Fixed without a new row

- lithos 4.6 (join fragment) and 13.9.5 / 13.9.6 no longer call the fluorite 8.2 rows proved: `q[0]`..`q[5]` and `mcu` print `C53904 thermal_intent_refuted` (116.5degC, 91.5degC), `drv` and `pad` stay proved; the three 13.9.6 thermal edit rows follow the fluorite 8.2 edit table; "three edits clear it" no longer claims exit 0 (N14-F58).

## 6. Refused or not done

- `temp_assumed` -> `part_temp` was respelled in 1.7 only. It remains in lithos 4.6, 10.1, 13.2, 13.7, 13.9, 14.5 (row ids, proof ids, goldens): a mechanical rename there changes ids that conformance pins. Unassigned in the plan; needs a package.
- The row-kind owner codes (`C53904 thermal_intent_refuted` etc.) are not retired in 4.11; plan decision 1 puts that after the row syntax lands.
- Member-by-member law listings for `std.math`, `std.linalg`, `std.dsp` were not written: the spec names too few members to list without inventing them.
- Plan section 10 "R20102 and `.q()` over normal specified twice": not confirmed. `R20102 kind_ambiguous_type` appears in 4.3 (rule) and 4.11 (registry), which is the normal pair; no duplicate `.q()` rule was found in the B-L2 files.
- No install steps were written: none exist.

## 7. Open

- Geometry kernel for `feldspar-cad` / `feldspar-mech` after the OCCT and Manifold exclusion (blocks hematite STEP read, toolchain 0.2). Owner.
- Are `ISC`, `Zlib`, `Unicode-3.0` on the shipped list? The owner's list does not name them. Owner.
- `cuprite:blinky@r1` board source is printed nowhere and `conformance/quartzite/_fixtures/` is absent; `conformance/cuprite/_fixtures/pkgs/lib.generic` is absent though 7.3b names it. Project 2 of 1.7 cannot be typed from the spec. Packages B-Q, B-C.
- `feldspar-opt` (linear, quadratic, semidefinite programs): proposed, not decided.
- IC-SOLVE signatures; the two R-i lints; the output licence scan (14.7.1 check 5): specified, in no tool.
- How a `std.math` law's error bound is established; whether a target `libm` remains an option at all under N14-L384.
- Simulator substep key (a finer step than the master tick) is not specified.
- The tag rule reads any annotated tag at `HEAD`; the spec has no "release tag" naming convention to narrow it.
