# Open owner questions (r2 audit round)

Status: current

Every question the r2 review tickets left for Logan, deduplicated, each with one recommendation,
ranked by what it blocks: A blocks Rust work now (kernel crates, checkpoint 0 retrofit), B blocks
spec closure of a product or its corpus, C blocks onboarding examples only. Sources:
`docs/spec_review/{AP08JPE,J970NWZ,V2PMYQM,DY3C2XS,2GJAT8A,XH6SC52,5E5KJS4,PHFFRPS,QCF4TWP}/`. A row id
`N14-...` is in [DECISIONS.md](../spec/DECISIONS.md) with status "Open" or "Applied, awaiting
confirmation"; the rest have no row yet. Up: [agent brief](agent_brief.md).

## A. Blocks Rust work now

| # | question | blocks | recommendation | source |
|---|---|---|---|---|
| A1 | New crate `regolith-elem` for the elementary enclosures (N14-L302, applied, awaiting confirmation) vs `regolith_num::elem` | T11e; retrofit of `regolith-uncertain`, `-rng`, `-profile` (two enclosure implementations exist today) | Confirm `regolith-elem`; 4.7 already points at its `profile_v1.toml` | DY3-5, 2GJAT8A F4 |
| A2 | Crate directories `crates/<area>/<crate>/` (N14-L303, awaiting confirmation; amends U-D35 "flat") | layer lint, every data path in 4.x and 14 | Confirm: it is the tree as built | DY3-6 |
| A3 | Hold `regolith-sym` (~EG8JNAW) until T31b freezes IC-STRUCT (N14-L305, awaiting confirmation) | landing of an in-progress branch | Confirm the hold | DY3-8 |
| A4 | `.grmb` models authored, checked by `layer_lint --model` (N14-L306, open), or generated from 14.2.2 (what ~B124YDD built); U-D39, IP-X6 | G2 design gate of every task | Authored, with the lint against the `crate-graph` fence; keep the generator only as a one-time bootstrap | DY3-9, grimble_code audit |
| A5 | Temporal words (`next always never eventually until`) reserved or contextual; scope of N14-L226 (`loop`, `derived` used as names in 12 corpus blocks and CANON K34) | `regolith-syntax` stage 2, the grammar | Contextual inside `require`/`expect`/`property` only; narrow N14-L226 to `if match for while select` | Q-AP-1, N14-L265 |
| A6 | Severity vocabulary: `off \| report \| error` (10.1 table, 13.11) vs `error`, `report`, `note` (10.1 prose) | `regolith-diag`, `records.schema.json` | `error \| report \| note`; `off` is never emitted, so not a severity; generate the schema from the 10.1 table | Q-AP-3 |
| A7 | Registry level class for fixed-`report`, not waivable codes (`R10107 line_end_or_tab_noncanonical`, `R25415 interval_half_open_quantity`) | `regolith-diag` code registry | A third class in 4.11 Levels with a CODES flag | Q-AP-2 |
| A8 | Exit class of `T50301 custody_missing` (in none today) | `regolith-diag` exit mapping | Class 1; list every `T503xx` by name in 10.1 | Q-AP-5 |
| A9 | One error mode, one code: split `R26004`, `R25407`, `R26310` | carry, band, proof-staleness crates | Add `R00814 carry_schema_invalid`, `R25416 stat_in_bound_position`, `R26346 read_set_incomplete` with RENUMBER rows | Q-AP-6 |
| A10 | "Codes are obligations ... a ledger row" (4.1, 13.11) vs the 4.6 ledger schema | `regolith-obligation`, the join | Restate: a code's check is closed-form at compile time, prints a diagnostic, makes no ledger row | Q-AP-10 |
| A11 | Whether angle is a dimension; compound kind names (N14-L262 left open) | `regolith-units` | Angle dimensionless (`rad` = 1), as N14-L293 `Hz = 1/s` already assumes; kind names from `units.tsv` only | 2GJAT8A F13, B5 |
| A12 | Absolute temperature in a multiplicative position; is absolute minus absolute pressure a delta | `regolith-units` kind rules | Only K (offset 0) multiplies, degC refused there; pressure: yes, a delta, as temperature (4.3 table) | 2GJAT8A F12, Q-AP-14 |
| A13 | Fold the 4.4 statistical-grade gate and `admit_attested` into the one admit rule | `regolith-obligation` `admit()` | Fold them in (one function, N14-L2) | 2GJAT8A F14 |
| A14 | `engine_hash` inside `canonical_body` for scope `any` | `regolith-hash`, `regolith-carry` | Move it out for scope `any` | 2GJAT8A F15 |
| A15 | 10.1 vs 4.8 custody: custody bytes, `appended_at` vs custody `date` | `regolith-carry` signing | One timestamp, the custody `date`; 10.1 owner aligns its record | 2GJAT8A F28 |
| A16 | `Q10401 attribute_unknown` vs `R10202 directive_unknown` in quartzite files | `regolith-syntax` directives | `R10202` everywhere; retire `Q10401` to it in RENUMBER and CODES | Q-AP-4 |
| A17 | Code that refuses `@` on a subject other than the two K1 forms | `regolith-syntax` stage 1 | `R10201 syntax_unexpected` as a CST check, no new code | Q-AP-9 |
| A18 | v0 Gaussian variates (N14-L297, awaiting confirmation: v0.5) vs a pinned v0 `norm` quantile | `regolith-rng`, scenario tiers | Confirm v0.5 | 2GJAT8A-16 |
| A19 | `transition_re` (a physical value) in the profile constants (N14-L285, open) | `regolith-profile` constants file | Move to a fluorite registry row with a source | 2GJAT8A-4 |
| A20 | Toolchain 0.1 has no independently releasable step | release plan | A 0.0.x "kernel and syntax" gate; `sym`, `network` to 0.2 unless a slice output needs them | Q-AP-8 |
| A21 | Is text report output normative | report goldens, `lithos-cli` | Compare report cases at record level; text goldens non-normative | Q-AP-7 |

## B. Blocks spec closure or corpus

| # | question | blocks | recommendation | source |
|---|---|---|---|---|
| B1 | `x.assume(T, ..)` is a check and refused in `no_trap` code (N14-Q170 item 1, applied, awaiting confirmation; amends 33.3) | quartzite 3.1, 23.2, 33.3 | Confirm (the old reading handed the engine an unchecked fact) | V2PMYQM S1-1 |
| B2 | Stack-guard hit: fault entry on an overflowed stack, LOCKUP | quartzite 23.5, 24.3, CANON K37 | Switch SP to a dedicated fault stack (or reserve below the guard) and check 24.3 against `stack - guard - reserve`; until then route the site through case (b) or (c) | V2PMYQM S1-3 |
| B3 | DMA ring half held by the consumer can be torn | quartzite 19, 30.1 | RTA obligation with a new `Q4xxxx ring_hold_exceeds_half_period`, plus `release -> void!Overrun` as run-time backstop | V2PMYQM S1-2 |
| B4 | Lost update in `x.write(f(x.read()))` | quartzite 21.1 | New stage 3 code `Q341xx shared_rmw_split` | V2PMYQM S2-2 |
| B5 | `panic_sites: 0` unreachable on a real part | quartzite 23.2 | Count premise-failure detection sites apart from program-chosen sites | V2PMYQM S2-3, gap1 D13 |
| B6 | `Q34123 error_dropped_on_return` refuses the s01 reference program | quartzite s32 stage 3 | Narrow it to `orelse {}` (silent fall-through) | V2PMYQM S2-4, XH6SC52 gap2 D4 |
| B7 | Local modules, `pub`, `pub use`, variant gating are undefined, yet have codes | quartzite 16.1 | Define in 16.1; until then one module per file, everything public | V2PMYQM S3-6, XH6SC52 gap2 D2 |
| B8 | Which of DMA HT, TC, TE a take enables | quartzite 6.x, 22.2 | Spell the enabled set on the take; default TC and TE | XH6SC52 gap3 5 |
| B9 | Witness field names of the s32 stage tables | quartzite 32, corpus | One witness column per stage table | XH6SC52 gap3 7 |
| B10 | `sections([..])` element form and const `tf` coefficients | quartzite 34.3 | Write poles and zeros as typed complex literals in one form; decide with 34.3's owner | XH6SC52 gap2 D8, gap1 D8 |
| B11 | Default temperature set of a heat path and `MassProps@1` is `boundary.temp_op` (N14-H48, awaiting confirmation); exchanger `ua` `valid.temp` | hematite 4.8, fluorite K70 | Confirm, and add an optional `over <band>` on `heat_path` and `valid.temp` on `ua` | J970NWZ P1, S3-7 |
| B12 | `Dynamics@1` base schema, off-axis inertia | CANON K44, K64, hematite 11.6, fluorite 6.1 | One CANON row with ports, causality, own-parts inertia, `coupling`; `inertia_about(<axis>)` | J970NWZ P2 |
| B13 | `within(eps)` on `vec`/`mat` observables | galena 6.4 | Per component | J970NWZ P3 |
| B14 | One action per step, first-enabled twin | galena device model | Refuse overlapping guards; reserve `DeviceModel.composition` | J970NWZ P4 |
| B15 | Unused binary FSM encodings | galena | Lower to the reset state, printed in the FSM table | J970NWZ P5 |
| B16 | `Interface@1` reserved v1 fields | CANON K8, galena 6.10 | Reserve `pull`, `slew`, `term`, `open_drain`, `inout`, `diff` | J970NWZ P6 |
| B17 | `bus_proto` time base | galena, lithos 2.6 flow 4 | Mark `.pin_level` or `.on_chip`; cycle rules only on `.on_chip` | J970NWZ P7 |
| B18 | `speed_sync` physical equality | fluorite, CANON K65 | Add `speed_mismatch: <band>` to the fluorite case space | J970NWZ P8 |
| B19 | Fatigue rows have no cycle range | CANON K39, hematite 7.5, 12.1 | `valid: { cycles }`, read outside is `R25901 outside_validity_domain` | J970NWZ P9 |
| B20 | No `.floor` round mode | galena 6.2, quartzite 8.1 | Add `.floor` beside `.trunc` in both | J970NWZ P10 |
| B21 | Regmap `in a..=b` on a multi-word field | galena 6.8 | Refuse with a new code | J970NWZ P11 |
| B22 | `theta_jp` typ vs guaranteed | cuprite facets, CANON K61 | `basis: .guaranteed \| .typ`; `.typ` is a two-sided `estimated` band | J970NWZ P12 |
| B23 | `SatFace` back-calculation sign; one-channel saturating PWM; controller output to `pct<u16>` | `std.control` 4.12, quartzite 5, 5.1a, 34.5 | `SatFace` carries `applied`; `Saturating<Pwm>` with a `max:` clamp on one channel; legalise `(v / v_supply).to(pct<u16>, .round, .sat)` | 2GJAT8A F5, V2PMYQM newbie 3, 4 |
| B24 | Raw byte transmit on `Usart<Tx>` | quartzite 19.1, app A | `tx.write(b: u8)`, `tx.write_all(buf: &[]u8)`, `waits`, same queue as `print` | V2PMYQM newbie 1 |
| B25 | Q661 Blinky `.output(initial: .released)` vs `Q27001 pin_initial_restated` | lithos 1.3, quartzite s01 | Amend Q661: the level comes from `safe(off:)` | Q-AP-11 |
| B26 | Member source set: which files `lithos check` compiles | lithos 10.2, 1.7 | Every file with the product's extension under the member, outside `derived/` and `.lithos/`; several items per member | Q-AP-12 |
| B27 | Project-proto face named like a keyword (`source`); cross-file visibility of a project `proto` | cuprite 7.6 | A face name is a NAME (keyword refused); a project proto is visible workspace-wide through `use` | 5E5KJS4 follow-ups |
| B28 | Two unrelated boards named `sensor_board` | cuprite 7.19, lithos 11.2 | Rename the 7.19 board `imu_board` | Q-AP-13 |
| B29 | Regulator input current on the input rail budget (cascaded `i_draw`) in v0 (N14-C90, applied, awaiting confirmation) vs v0.5 (N14-C76) | cuprite 7.11, 7.21, case `C50601_current_rating__regulator_cascade` | Confirm v0: 7.10 already defines the input current; a cascaded LDO overload passes otherwise | PHFFRPS vet S1-5 |
| B30 | Pin-pair voltage limit spelling `vgs: { pins: (g, s), .. }` (N14-C87, awaiting confirmation) vs key `v(g, s)` | cuprite 7.3 facet grammar, `lib.fx` fixtures | Keep `pins: (a, b)`: a record key, no new key grammar | PHFFRPS vet S1-2 (c) |
| B31 | Split `C50101 unconnected_pin` note `internal_node_split` into a new `C50103 internal_node_split` | CODES, one case rename | Split it: a short read as "unconnected" misleads | PHFFRPS proposals |
| B32 | I2C bus speed mode field (`i2c: { <periph>: { mode: .sm \| .fm \| .fm_plus } }`); the fixtures already write an undefined spelling | cuprite E10 rise-time limit, `lib.fx` fixtures | Adopt the field on the controller; absent it `unproved: missing_fact <bus>.mode` | PHFFRPS vet S2-2 |
| B33 | Eleven unchecked rules listed in 7.21 "Not checked in v0": `off` rail back-feed (S2-5), outputs below POR (S2-10), hot-plug overshoot (S2-11), current sharing (S2-13), decoupling presence (S2-15), E12 ground derivation (S3-3), `esd` level (S3-4), `unused: analog` (S3-5), converter duty and headroom (S3-6), supervisor threshold (S3-7), `Cdv/dt` and reverse recovery (S3-10); also S2-12 v0 `C50602 power_rating`, S2-14 H14 ESR term, S2-16 transition energy, S2-7 filter charge sharing | cuprite soundness at v0 | Take S2-15, S2-11 and S3-6 into v0 (cheap, common board faults); leave the rest in 7.21 with their interims | PHFFRPS proposals |

## C. Blocks onboarding examples only

| # | question | recommendation | source |
|---|---|---|---|
| C1 | Which starter fixtures ship: a complete Blinky workspace, `cuprite:dev_board@b`, a smallest galena design, the `shop.example.*` packages, a fluorite 8.0b, a minimal quartzite board and flash page | Ship them as conformance fixtures, one ticket per product, after A5, B25, B26 | Q-AP N1, J970NWZ P13, V2PMYQM newbie 9 |
| C2 | UART echo and PID examples | Write them once B23 and B24 are decided | V2PMYQM examples |

## Not owner questions (routed work, listed so nothing is lost)

- Grammar gate findings (`tools/grammar`, N14-L307): the Notation defines no postfix `?` used in `logic`; corpus inputs the PEG refuses (`hardened if`, `bound .. benign(..)`, `+|=` in `lock`, filter `state` clauses, `anytime .. step budget`, `mux .. shared`); see `docs/spec_review/QCF4TWP/indep_results.md`.
- AP08JPE routed edits: 4.11 R10102 words, 11.11 exit class wording, 4.6 `Waiver.when`, `lithos/00_README.md` reading order, conformance cases for N14-L264/L265/L268, `R26338 dynamics_hand_unlinked` code-list home, `Marker::Affinity` in 4.10, quartzite G.1b timed-block spelling.
- J970NWZ: lithos 3.7 notes (N6, N9), galena corpus (G30204 card, `esc_f_bus` fixture, a refuse case), F1 `f_sck_max` re-derivation.
- 2GJAT8A: crate changes for N14-L282..L296 and the corpus vector copies under `conformance/lithos/`.
- XH6SC52: gap1 D4, D5 fixtures, D18 `rot3` example, gap2 D6 cards, D9, D10 preludes.
- PHFFRPS: lithos 10.1 First errors rows for six cuprite codes, lithos 1.7 starter files, `docs/spec/README.md` says `handoff/`, a second complete board.
- 5E5KJS4: quartzite startup config of `as <row> pull(..)`; board_study re-checks of nine boards.

## Id collisions and contradictions resolved when the rows were appended (~PJ01FMN)

1. Three tickets asked for "the next free N14-L": AP08JPE `P-AP-1..19` -> N14-L263..L281, 2GJAT8A `2GJAT8A-1..16` -> N14-L282..L297, DY3C2XS `DY3-1..9` -> N14-L298..L306; N14-L307 records the ~QCF4TWP grammar import. Spec cites of `2GJAT8A-<n>` were replaced. 5E5KJS4 N14-C77..C85 and PHFFRPS N14-C86..C93 kept their ids (no overlap). J970NWZ (N14-M216..M221, H48, H49, F55, F56) and V2PMYQM (N14-Q170) had no collision.
2. 2GJAT8A F4 (`regolith_num::elem`) vs DY3-5 (crate `regolith-elem`): DY3-5 recorded (14 wins on crate boundaries), awaiting confirmation (A1); 4.7 `profile_v1.toml` path follows it.
3. 2GJAT8A H6, H7 flat paths `crates/regolith-<x>/` vs DY3-6 `crates/<area>/<crate>/` (the tree): paths in 4.1, 4.3, 4.7, 4.8, 14.3, 14.4 rewritten to the tree.
4. N14-L225 and P-AP-1 ("checker not delivered") vs ~QCF4TWP (imported, runs): N14-L307; grammar.ebnf.md status sentence updated.
5. V2PMYQM item 1 vs 33.3; N14-C90 vs N14-C76 (v0.5): both rows annotated "awaiting confirmation" (B1, B29).
6. DY3-9 (authored models) vs ~B124YDD (generator reads 14.2): open, N14-L306 (A4). The `DY3-9` cite in `design/model.grmb` and `tools/arch_to_grmb.py` (leased by ~PB0CAZW) still reads `DY3-9`: change it to N14-L306 there.
7. Q-AP-1 vs N14-L226 (corpus uses `loop`, `derived` as names): N14-L226 annotated, open (A5).
8. Amendments annotated on the amended rows: N14-C62, C65, C69, C70 (by C80, C79, C83, C81), N14-M195 (by L279), N14-L211, L219, U-D35, U-D36, U-D37 (by L298, L303, L304), IP-11 (adds `regolith-carry` per N14-L213).
9. Duplicates merged here: V2PMYQM S2-4 = XH6SC52 gap2 D4 (B6); V2PMYQM S3-6 = gap2 D2 (B7); 2GJAT8A F5 with V2PMYQM newbie 3, 4 (B23); Q-AP-14 with 2GJAT8A F12 (A12); Q-AP N1, J970NWZ P13, V2PMYQM newbie 9 (C1).
