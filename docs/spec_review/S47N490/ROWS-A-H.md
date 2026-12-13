# ROWS-A-H -- package A-H (hematite), ticket S47N490
Status: current

Files edited: docs/spec/hematite/HEMATITE_SPEC.md, HEMATITE_SPEC_part2.md. No gate was run.
Not edited (Wave C): DECISIONS.md, CODES.md, cards/CARDS.md, HEMATITE_SPEC_part3.md, conformance/.

## Decision rows

| Row | Decision | Where |
|---|---|---|
| N14-H52 | Lug load resolution. The case force at the hole is resolved in the lug's axes: `u_a` = `toward`, `u_n` = `face` normal, `u_t = u_n x u_a`; `F_axial = \|f . u_a\|`, `F_tr = \|f . u_t\|`, `F_oop = \|f . u_n\|`, upper limit of each magnitude band; zero only when the band is `0N..=0N`. Axial modes read `F_axial`. `F_tr != 0` requires `transverse` (`H51702 in_plane_transverse_unmodelled`). `F_oop != 0` or a moment at the lug is refused (`H51701 out_of_plane_unmodelled`), with or without `transverse`. `transverse` requires the three axial modes listed, else `unproved: axial_capacity_incomplete`; `P_axial` = least of their capacities. `transverse_efficiency` is per check form (yield curve on limit, ultimate curve on ultimate). | 7.1, 7.4, 14 code table, 15.2 |
| N14-H53 | New code `H51702 in_plane_transverse_unmodelled`; `H51701 out_of_plane_unmodelled` keeps number and slug, meaning narrowed to the face-normal component (and moments) and its fix-it no longer says "add `transverse`". | 14 code table |
| N14-H54 | Every printed `yield` carries `(centered, no shift)` until a `shift:` input ships. | 4.3, 15.1 report |
| N14-H55 | `mass(<assembly>)` sums part rows and every row of every `fasteners:` list (one instance per mate), prints the fastener count; fastener rows gain optional `mass` (band); a listed row without it gives `unproved: fastener_mass_missing`. | 2.4 method table, 5.5 fastener fields, 7.10 |
| N14-H56 | `MassProps@1` gains `surface: {area: Band<m^2>, faces: {<datum>: Band<m^2>}}`. Only `.hi` is a bound. Exact fragment: `area.hi` = sum of primitive boundary areas at upper size limits, face `.hi` = primitive face area on that plane, no cut subtracted (`proved`); `.lo` = 0 unless single primitive. Producer body: producer values, `model_derived`; a bracket does not bound area. Read by fluorite N14-F59. | 11.2 edge rows |
| N14-H69 | Every example import of an `.assumed` package is `use shop.example.materials as mat assumed;` (10 fences, plus `std.materials` in 12.2); grammar `use_line` gains `["assumed"]`; 15.0 line-by-line explains it. Follows N14-L366. | 13.1, 15.0..15.7, 9 example, 12.2 |

## Codes (for CODES.md and CARDS.md, Wave C)

| Code | Change | Message |
|---|---|---|
| `H51702 in_plane_transverse_unmodelled` | new, v0, hematite, 7.4 | "`<case>` has an in-plane component `<f>` across the axis of lug `<part>` and `method:` has no `transverse`. Add `+ transverse` and `transverse_efficiency: <band> source ..`." |
| `H51701 out_of_plane_unmodelled` | message and trigger changed | "`<case>` has a component `<f>` along the face normal of lug `<part>` (or a moment at it). v0 has no lug bending mode and `transverse` does not cover it. Carry that component on another part." |

H51702 was free in docs/ at edit time (grep). CARDS.md:2226 still carries the old H51701 text.

## New `unproved:` reasons (for the N14-L357 table and part2 14 reason table)

| Reason | Kind | Next step |
|---|---|---|
| `axial_capacity_incomplete` | `static` on a lug with `transverse` but not all of `net_section_tension`, `bearing_stress`, `shear_out` | list all three |
| `fastener_mass_missing` | `mass(<assembly>)` with a listed fastener row lacking `mass` | add `mass` to the package row |

## Other registry notes

- Schema: `MassProps@1` field `surface` (hash change for every `mass_props` carry); fastener row field `mass`.
- Keyword: `assumed` in `use_line` position (owned by A-L, N14-L366).
- Symbol renamed in 7.4: `k_tru` -> `k_tr` (the key serves the yield or the ultimate coefficient by check form).
- Conformance cases wanted: in-plane transverse with and without `transverse`; face-normal load with `transverse` (still refused); moment on a lug; load toward the root; `transverse` without the three axial modes; rotated lug frame giving a band that contains zero.

## Premises checked

- Mechanics are the oblique-lug interaction of the cited methods (part3 parity row: Bruhn D1, NASA lug memoranda): `R_a^1.6 + R_tr^1.6 = 1`, `R_tr = F_tr / (K * A_br * F_t)`, `A_br = d * t`, axial capacity = least of bearing/shear-out and net tension. Written from memory of the method; no copy of the source was available here, so parity row 6 (part3 section 17) must confirm exponent and capacity definition before freeze.
- The old 7.4 formula was already the in-plane form; the defect was the trigger (only "out-of-plane" required the mode), the undefined `F_axial`/`F_tr`, and `F` in the axial rows being unresolved. All three fixed.
- hematite uses plain `F / A` axial forms without the method's `K_br`/`K_t` efficiency factors; unchanged here (existing HR3 risk, part3).
- 15.2: `lug_l = rot_y(90deg)` of `base`, `face` normal `-x` in `lug_l`, so `u_a` = base y, `u_n` = base z, `u_t` = base x (signs aside). The `+y` load is pure axial; existing margins stand. New edit: `[3kN, 10kN, 0N]` with `k_tr.lo = 0.70` gives ultimate margin 0.011 (was 0.15 on axial modes alone).
- Not verified: that `m` is a legal key of a lug `load_case` in every path (7.2 names `f`, `m`, `pressure`); that lithos 3.6 states N14-L366 in the same words (A-L runs in parallel).
- Open for B-H: part3 16.2 "Not checked" should list lug bending and the `transverse_efficiency` geometry match; 2.3/15 prose "`[assumed: authored]`" unchanged.
