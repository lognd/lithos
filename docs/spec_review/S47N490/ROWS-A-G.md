# ROWS-A-G -- package A-G (galena), ticket S47N490
Status: current

Wave A. Files edited: docs/spec/galena/6_15_v0_cut_and_tiers.md, 6_9_build_report_and_ledger.md,
6_2_type_spine.md. Nothing else was edited. No gate script ran; nothing was parsed or built.
Wave C applies the rows below to DECISIONS.md, 6_16, CODES.md, 6_13, CARDS.md, 3_a, keywords.tsv.

## Premises checked

| Premise | Result | Evidence |
|---|---|---|
| ECP5 kit emits `IO_TYPE` unchecked (E4) | confirmed | 6.15 Pins bullet checked only that a line names a netlist port; 6.2 said "a v0 build does not check FPGA bank legality"; cuprite 7.5:5 E11 v0.5 |
| the facts the check needs exist | confirmed | cuprite 7.3:111 pin field `bank` (exported in `pin_map`); 7.3:112 facet `io_standards: { bank: [ { vccio, standards } ] }`; rail band in `board_netlist` |
| `G90105 constraint_unsupported` fits | confirmed | 6.13:148 error, not waivable, stage 9; the iCE40 kit already used it for a bank-rail disagreement (6.15) |
| timing claims above `estimated` today | none | 6.9 already grades "timing met" `estimated`; GA-39 adds the cap as a rule plus the printed note |
| `hold_reported: unsupported` means no hold check | NOT as stated | Path check row 7 refuses logged and SDF-minimum hold violations; what is missing is per-domain hold slack. Note text says so. |
| `q<` in 6.9 | none found | respell touched 6.2 and 6.15 only; 6.9 gained the print rule |

## Decision rows

| id | Decision | Tier | Reason | Where |
|---|---|---|---|---|
| GA-38 | Both v0 kits check every `io_standard` demand, before the flow runs, against the bank of the bound ball (`pin_map`), the band of the rail on that bank's VCCIO pins (`board_netlist`) and the part facet's `io_standards` row. A standard not legal there, or any of those facts missing or ambiguous (no `bank`, no or several VCCIO rails, no row, no or several entries inside the rail band), is `G90105 constraint_unsupported` note `bank_vccio`. No `unproved` outcome, no default voltage, not waivable. Independent of cuprite E11 (`C51102 io_standard_illegal`, N14-C104). Amends Q118, Q371. | v0 | LVCMOS33 on a 1.8 V bank built and released (plan E4); a table lookup | galena 6.15 (ECP5 Bank IO standard, iCE40 Pins, table row Register map and pins), 6.2 Pins and constraints, 6.9 Fabric row |
| GA-39 | A `timing.*` claim grades at most `estimated`, whatever produced the `impl_result`, (a) on a kit with `hold_reported: unsupported`, note `hold_unchecked`; (b) when a `constraint_not_emitted` line touches its domain, note `constraint_not_emitted`. The note is printed on the row (Claims, Timing claims, ledger, `.view` slack cells). No policy key lifts the cap. No check added or removed. | v0 | an honest grade (plan decision 12) | galena 6.9 Timing grade cap; 6.15 kit Timing facts and Constraint lines bullets |
| GA-52 | Signed fixed point is spelled `sq<m, n>` (was `q<m, n>`); `uq<m, n>` unchanged. Type row states "m includes the sign bit". Every report section, diagnostic, hover and `.view` line naming a fixed-point type prints width and range: `sq<3,12> (15 bits, -4..=4-2^-12)`. Follows lithos N14-L369. | v0 | `q<3,12>` was read as 16 bits, -8..8 (poll P3) | galena 6.2 (type row, all tables and fences), 6.15 Types and Conversions rows, 6.9 Names row and gutter paragraph |

## Codes

No new code. Changed rows (for CODES.md and 6.13):

| Code | Change |
|---|---|
| `G90105 constraint_unsupported` | new note `bank_vccio`: "`io_standard` `<std>` of field `<field>` (ball `<ball>`) is not legal in bank `<bank>` at VCCIO `<rail>` `<band>`; legal there: `<list>`", or "bank `<bank>` VCCIO cannot be read: `<missing fact>`". Fix: change the standard, move the pin, change the bank rail, or state the missing board or facet fact. Message template gains the alternative. Tier v0. |

Notes (not codes) on timing rows: `hold_unchecked`, `constraint_not_emitted`. If lithos N14-L357 lists row
notes beside the `unproved:` reason table, add both there.

## 3.A retired spelling

| Old | New | Product | Decision |
|---|---|---|---|
| `q<m, n>` (type; also `q<m, n, Dim>`) | `sq<m, n>` | galena | GA-52 (lithos N14-L369) |

## Registry / keywords

| Word | Change |
|---|---|
| `q` (galena type word) | retired; `sq` added, same kind and tier |

## Conformance (C-3)

- ECP5 kit suite: LVCMOS33 demand on a 1.8 V bank; a demand on a bank whose VCCIO rail is unstated. Both
  `G90105 constraint_unsupported` note `bank_vccio`, no flow run. Listed in 6.15.
- A88 card: add the `bank_vccio` cases; cuprite card for `C51102 io_standard_illegal` moves to v0 with N14-C104.
- One case per retired spelling `q<m, n>`.
- A timing claim row on the ECP5 kit printing `hold_unchecked`; one with a `constraint_not_emitted` note.

## Left for other packages (not edited here)

- `q<` remains in galena 6.3 to 6.8, 6.10 to 6.14, 6.16, README, CARDS.md (B-G, C-3) and in quartzite (B-Q).
- 6.10:56 still says the demands are "checked by cuprite"; 6.10 should cite the kit check (B-G).
- 6.13:148 and :197, 6.16 index rows GA-38, GA-39, GA-52 (C-1, C-2).
- cuprite 7.5, 7.21, 7.18, 7.3:112 "v0.5" wording for `C51102 io_standard_illegal` (A-C).

## Deviations from the plan, for the dispatcher

1. Plan row GA-39 names one note, `hold_unchecked`, for both cases. An unemitted crossing constraint is not a hold
   matter, so case (b) uses the existing report word `constraint_not_emitted` as its note. One word to change in
   6.9 and 6.15 if a single note is wanted.
2. GA-38 was applied to the iCE40 kit too (same facts, same note); the plan row names only ECP5. The iCE40 text
   already refused a disagreement but did not say what a missing fact does.
3. The per-case sentence in 6.15 cites the `axis` form of N14-C108 (Wave B, not landed).
4. Legality table is the part facet's `io_standards`, not a kit-internal table; a kit board package whose FPGA
   facet lacks the row is refused, so A-C / N14-C105 must print `io_standards` in the kit board facets.
