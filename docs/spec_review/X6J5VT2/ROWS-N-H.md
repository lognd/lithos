# ROWS-N-H: decisions_overnight applied to cuprite, galena, hematite, fluorite; ticket ~X6J5VT2
Status: current

Package N-H, 2026-12-13. Edited: cuprite 7.2, 7.3, 7.3a, 7.3b, 7.4, 7.16, 7.17, 7.18, 7.20, 7.20a,
7.21; galena README, 6.0, 6.1, 6.4, 6.5, 6.7, 6.9, 6.10, 6.11, 6.14, 6.15; hematite README, parts 1-3;
fluorite parts 1-3. Not edited: DECISIONS, CODES, GLOSSARY, registry/, every cards/CARDS.md,
conformance/, product decision indexes (cuprite 7.22, galena 6.16, hematite 19, fluorite 12), lithos/,
quartzite/. No gate script ran; nothing was parsed (no parser for these products is in the tree).
No git write, no frob command but the lease renewal. Sources: decisions_overnight.md (ids in the
last column), numerics_design.md (nd), PLAN.md 13-16. Row numbers were free in docs/spec and
docs/spec_review when written (maxima seen: N14-C145, N14-H72, N14-F75, GA-54); the merge renumbers
on a clash.

## 1. Premises checked

| Premise | Verdict | Evidence |
|---|---|---|
| Walker is written with a band exponent on dimensioned bases | CONFIRMED | hematite 7.5 `S_max^(1 - gamma) * S_a^gamma`; respelled |
| other non-integer powers (nd F9) | CHECKED, all inside the rule | hematite `R^1.6`, `^(1/1.6)`: exact rationals 8/5, 5/8 on dimensionless ratios; `(S_ar / sf_eff)^(1/b)`: band exponent, dimensionless base `> 0`; fluorite `(.. + 1)^(1/4)`: rational, dimensionless base `>= 1`. One sentence added at each |
| `ddegF` appears in these products | FALSE | no hit in the four products outside cards. hematite 0 still offered `delta(<q>)`; removed. `degR` is absent from units.tsv (rows 56, 57 hold `ddegC`, `ddegF`) |
| the STM32G4 fixture part | `lib.st.stm32g474ceu6` | cuprite 7.19 (two boards), 7.3 `reset_flags`. Orderable suffix and stock not checked |
| the two Lattice kit packages exist by name | CONFIRMED | cuprite 7.3b, galena 6.15; neither is written yet (7.3b says so) |
| `cases.max` default | already 1024 | cuprite 7.4. No 7.19 board declares an `axis` or facet `states`: largest count there is 1 |
| FEA closes a strength row at `estimated` | FALSE already | hematite 2.4, 14.4, 16.2; lithos N14-L94, N14-L98. Restated once in 8.4 |
| OCCT question open in hematite 1.3 | CONFIRMED, now closed | 1.3 held an OPEN owner item; five examples write STEP bodies |
| Verilator is the v0 executing engine | CONFIRMED | galena 6.9, 6.15; the 6.11 release design ran six tests on `twin(impl)` |
| `inout` / open-drain tier | was v1, not v0.5 | galena 6.10, 6.15 |
| attested closed-flow adapter tier | was v0.5 | galena 6.15; S6 says none before v1 |
| `bom` view, declared `refdes` | were v1 (Q65, Q106) | cuprite 7.20, 7.20a, 7.21 |
| a `todo;` board may hold parts and nets | grammar already admits it | 7.3a `board_entry`; only the prose restricted it to ports |
| quartzite expects the stub from cuprite | CONFIRMED | quartzite 00_front/01_first_programs (N14-Q218) |
| `stored` setting fits without a new value source (C11) | CONFIRMED | facet `settings .. from register(.., reset:)`; one new row kind |
| C14 provers-in-0.2 sentence | already in 7.21 (Rows other products prove) | no edit |

## 2. Decision rows (for DECISIONS.md)

| Row | Decision | Where | From |
|---|---|---|---|
| N14-C146 | Part generators are v0: `cup facet new --from cubemx: \| atdf: \| bsdl: \| ibis: \| csv:` over a vendor file the user supplies; lithos ships and copies none; header key `generated_from` (name, sha256); every generated field is leaf class `authored` with `source generated(<format>, "<file>")`; absent numbers stay absent; deterministic output, no overwrite without `--force`. Per-format field mapping NOT specified (UNVERIFIED). `cup import kicad` and `kicad_sym:` stay v0.5. Amends N14-L13, N14-C2 | 7.3, 7.3b, 7.21 | Z1, S2, L15 |
| N14-C147 | First-party v0 facets, grade `authored`: `lib.st.stm32g474ceu6`, one STM32G0 part, ATmega328P, and the two kit board packages. STM32G0 part number, ATmega328P variant, dev boards, stock: UNVERIFIED, none asserted, neither facet written. RP2040 first on v0.5 | 7.3b, 7.21 | S1 |
| N14-C148 | A `todo;` stub board may hold the programmable part, `boot`, `identity`, `axis` and the nets a program takes. Its `board_netlist` facts are leaf class `contract` (release only by `admit_contract`); facet-only checks run (`C52201 af_illegal`, `C52202 af_conflict`, `C53117 boot_incomplete`); no ERC, rail solve or case enumeration (`not run: stub`). Bootloader and application are two programs over one board; no new form | 7.2, 7.21 | Z4 |
| N14-C149 | v0: derived `bom` view, one list per `.build` point with a `dnp` list; declared `refdes { by_class: {..}, parts: {..} }`; `C53120 refdes_conflict`. v0.5 (named only): arranged schematic view, signed release record, generic passive slots that survive substitution. Amends Q65, Q106 | 7.3a, 7.16, 7.17, 7.18, 7.20, 7.20a, 7.21 | S7 |
| N14-C150 | Row kind `stored`: `require stored <part>.<setting>: == <value> source ".." [proved_by <unit>] [at assumed];` id `cuprite:<board>.stored.<part>.<setting>`; with it the setting's reset value is `<value>` at the row's grade; unproved blocks release, waivable. No new value source | 7.3, 7.3a | C11 |
| GA-55 | The first-party IR evaluator (engine id `galena`, two-state, levelized, cycle-based, no `[engines]` line) is the v0 `sim` engine; posture `simulated(galena, n)`. Verilator and iverilog are test-only oracles, never needed by a user build, test, ledger row or release. `twin(impl)` moves to v0.5 on `galena` with first-party kit cell models. A vendor body in `sim` is stepped by its model (`vendor_body_by_model`), else `unproved: vendor_body_unsimulated`. 6.11 tests respelled `twin(impl)` -> `sim` (8 sites). Amends L2, Q237. FLAG: schedule cost | 6.0, 6.1, 6.4, 6.5, 6.7, 6.9, 6.11, 6.14, 6.15 | L6 |
| GA-56 | Yosys, nextpnr, `ecppack`, `icepack`, device databases and formal engines stay external user-installed processes, pinned, never bundled; a licence line per engine id in lithos 14.7; one that fails the family rule is not a default. All licences UNVERIFIED | 6.0, 6.15 | L11 |
| GA-57 | `inout` and `drive: .open_drain` are v0.5 (from v1); v0 refusal prints the workaround (`<n>_o`, `<n>_oe`, `<n>_i` at `top`, joined outside the fabric). `pull:`, `slew:`, `term:` stay v1 | 6.0, 6.10, 6.15 | S3 |
| GA-58 | v0.5: source-synchronous capture form; checked synchronous crossing between related PLL outputs. v0: related clocks are asynchronous. Lattice only through 0.x; attested closed-flow adapter moves v0.5 -> v1; further vendors as data-only kit records; no soft CPU before v1 | README, 6.0, 6.15 | S4, S5, S6 |
| N14-H73 | No B-rep kernel in the product: no shipped artifact links or runs OCCT or Manifold. No `Body@1` in v0 or v0.5. A `feldspar.cad.step(..)` body parses and is unread: binding `not run: step_reader_absent`; body-reading rows `unproved: step_reader_absent`; datum-only rows evaluate with note `body_unread`; one counted waiver `assumed(body_unread, ..)` per such part at release. 3.4, 3.5, 8.3 kept as the contract of a later MIT-compatible reader. Closes the 1.3 owner item | 1.2, 1.3, 2.1, 2.4, 3.4, 8.2, 11, 13.1, 14.4, 15 head, 16.1, 16.3, 17, 18, README | Z6, L1, L8 |
| N14-H74 | CalculiX and Code_Aster are test-only oracles; `feldspar-fea` is not a product pack. FEA product function is first-party `feldspar.fea_lite`, v0.5; a v0 `derived feldspar.fea.*` is `H10001 construct_outside_tier`. v0 has no `sim` backend in hematite. An FEA result never closes at `estimated` | 1.2, 8.2, 8.4, 9.1, 16.1, 16.2, 17, 18 | L10, S9 |
| N14-H75 | Check kind `fastener(mate:, case:)`, v0: keys `method` (`bolt_tension`, `bolt_shear`), `preload`; bolt load `preload.hi + F_t.hi`; linear interaction `R_t + R_s`; a moment at the mate is `unproved: fastener_moment_unmodelled`. Fastener row fields `a_s`, `proof_strength`, `ultimate_strength`, `shear_yield`, `shear_ultimate`: no value asserted | 2.4, 7.1, 7.9a, 14.4, 16.1, 16.2, 17 | S9 |
| N14-H76 | `for <i> in a..=b { .. }` patterns are v0 (datums, edges; instances, mates, fits, stacks, keeps, checks); instances named `x[i]`, expanded before resolution and hashing. Reverses CUT-HE-1 for patterns only | 3.9, 13.1, 16.1, 16.2, 17 | S9 |
| N14-H77 | Inline `deflection` closed forms: v0.5, named, not specified | 16.1, 16.2 | S9 |
| N14-H78 | Walker is `S_max * (S_a / S_max)^gamma`; the power rule stated once in 7.5 (band or irrational exponent: dimensionless base; non-integer exponent: base proved `>= 0`) | 7.4, 7.5 | ND6, ND1 |
| N14-H79 | No `delta(..)`; a temperature difference is `K` or `degR`; `ddegF` retired with no replacement | 0 | C1, Z6 |
| N14-F76 | The same for fluorite; amends N14-F71 | 0 | C1 |
| N14-F77 | `h: natural(<row>, l:)` on `convect`, v0: `Nu = c * Ra^n` row with `valid`, `scatter` and a `gas` record; lowered to a boxed film band, so the solve is unchanged; four domain checks, all `F50401 correlation_out_of_range`. No coefficient asserted | 2.4, 5.1, 9, 10, 11.1 | S10 |
| N14-F78 | `implementation: bounds("<set>")`: property bands from the row's own `bounds` set, inline envelope, no engine; v0 for water and ethylene-glycol/water. CoolProp kept only if its licence passes (UNVERIFIED). Amends CUT-FL-5 | 2.6, 5.1, 9, 10, 11.1 | S10, L12 |
| N14-F79 | Single-capacitance transient bound: v0.5, named, not specified. Spreading edge was already v0.5 | 9 | S10 |

## 3. Codes, reasons, notes

| Kind | Item | Product |
|---|---|---|
| new code | `C53120 refdes_conflict` (error, cuprite check, v0; row added to 7.18) | cuprite |
| new unproved reason | `step_reader_absent`, `fastener_moment_unmodelled`, `fastener_mode_missing` (14.4 rows added) | hematite |
| new unproved reason | `vendor_body_unsimulated` | galena |
| new report note | `body_unread`; `not run: step_reader_absent` | hematite |
| new report note | `vendor_body_by_model(<inst>)` | galena |
| new report note | `not run: stub` | cuprite |
| new waiver slug | `body_unread` | hematite |
| no subject left in v0 | `H50801 datum_unbound`, `H50901 step_units_mismatch`, `H51001 fea_unbalanced`, `H51002 fea_convergence_missing`, `H51101 fea_in_proof` on a v0 workspace; `M00120 engine_missing`, `M00122 engine_absent` for a simulator | hematite, galena |
| reused, no new code | `H10001 construct_outside_tier`, `G10001 construct_outside_tier`; `H50301 allowable_without_basis` for a fastener row field; `F50401 correlation_out_of_range`, `F50902 barometric_pressure_missing`, `R25901 outside_validity_domain`, `R26301 export_unproved` | -- |

## 4. Words (keywords.tsv, product keyword tables)

| Product | Word | Class |
|---|---|---|
| cuprite | `refdes` (board entry), `by_class`, `parts` (its keys); `stored` (`std.rows`); `generated_from` (facet header key); `generated(..)` (source locator); CLI formats `cubemx:`, `atdf:`, `bsdl:`, `ibis:`, `csv:`; view `bom` (now v0) | entry, keys, row kind, locator |
| galena | engine id `galena` (was v0.5) | engine |
| hematite | `fastener` (check kind), `bolt_tension`, `bolt_shear` (modes), `preload` (check key); fastener row fields `a_s`, `proof_strength`, `ultimate_strength`, `shear_yield`, `shear_ultimate`; `for .. in` admitted (3.3 product table of the consolidated grammar: add hematite) | kind, modes, key, fields |
| fluorite | `natural(..)`, `bounds(..)`; package `std.films` with row fields `orientation`, `law { c, n }`, `gas { k, group, pr, valid }` | call, package |
| units.tsv | add `degR`; drop `ddegF` (and `ddegC` if still present) | C-2 |

## 5. Retired spellings (3.A) and cut-register moves

- 3.A: `S_max^(1 - gamma) * S_a^gamma` is prose, not source: no row. `ddegF` -> `degR` (or `K`). `runs [twin(impl)]` in v0 -> `sim` (tier refusal, not a retirement).
- Cut register: CUT-HE-1 (patterns to v0); CUT-FL-5 (water and EG/water `bounds` to v0); Q65, Q106 (v1 -> v0); galena `inout`/open-drain v1 -> v0.5; attested adapter v0.5 -> v1; IR evaluator v0.5 -> v0; `twin(impl)` v0 -> v0.5; hematite `Body@1`, `bounding`, PMI compare -> later; hematite `sim(host(..))` and `FeaResult@1` v0 -> v0.5; `cup facet new` vendor formats v0.5 -> v0.
- Decision indexes still stale for C-1: galena 6.16 rows L2, Q9; hematite 19 H-D2, H-D12, H-D89; fluorite 12 F-D38, F-D48; cuprite 7.22.

## 6. Not applied, conflicts, handoffs

- C7 NOT applied. Wave B landed the one-shot rules and the `interlocked(..)` row in v0 with a quartzite arm and fire form (N14-C139, quartzite s19); C7 asks for describe-only in v0 and the prover in v0.5. Both block release on no proof. Reversing it needs a matching quartzite edit: dispatcher decides.
- C10 NOT applied as worded: `Motor.bldc` is a shipped proto (N14-C143), not a project proto with `Motor.three_phase` named later.
- C3, C4, C5, C6, C8, C9, C14, C16: already in cuprite from Wave B (N14-C137..C145, 7.21); only cross-references added (galena 6.15 reads the declared `v_oc` range).
- Cross-product: fluorite 8.2 and 8.2b read `lid.surface.area` of a hematite STEP body. Under N14-H73 that value is unpublished; noted at the fixture. What fluorite does with an `of:` whose part publishes no `surface` is NOT specified. The clean fix is to redraw the 15.5 / 15.5a lid in exact primitives (C-3 or a hematite follow-up); the section 15 reports were not re-derived.
- hematite examples (a), (d), (f) and the lid of (e), (e') keep their STEP lines and their printed reports (contract of a later reader); cards and conformance cases that expect binding rows need a C-3 pass.
- galena: std property postures and the 6.11 prose now say `sim` / `simulated(galena, n)`; cards still say `verilator` (C-3). lithos 10.3, 14.7.1 still list Verilator as a product engine (N-L noted the same).
- quartzite: owns the SVD `.qzp` generator text and `exit to(image)`; cuprite 7.2 only points there.
- lithos 4.3 still says `ddegF` "stays in the unit table until"; lithos consolidated grammar product table needs hematite on the `for` row.

## 7. Not verified

- Every licence named: OCCT, Manifold, CalculiX, Code_Aster, Verilator, iverilog, Yosys, nextpnr, Project Trellis, IceStorm, eqy, CoolProp, vendor data file terms.
- Part numbers, variants, dev boards, stock (N14-C147). Which fields each vendor format carries (N14-C146).
- No value of any fastener row field, film correlation coefficient, gas property or media bound is asserted anywhere in this package.
- The fastener forms (bolt load factor 1, linear interaction) are conservative by the argument printed in 7.9a; they were not checked against a published method.
- `natural(..)` monotonicity holds for `n > 0` and positive factors as stated; no row was evaluated.
- New text was not run through any parser, formatter or gate.
