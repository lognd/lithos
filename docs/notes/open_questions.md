# Open owner questions (r2 audit round)

Status: current

On 2026-12-12 Logan passed the r2 questions to a delegated design decider (ticket ~D5YA5NX). Every
question of the earlier list is decided below with its row in [DECISIONS.md](../spec/DECISIONS.md);
a delegated row starts "Decided by delegated design decider, Logan may overrule" and Logan's word
reverses it. Section 1 is what stays open for Logan. Cases the rows touch:
[AFFECTED.md](../spec_review/D5YA5NX/AFFECTED.md). Up: [agent brief](agent_brief.md).

## 1. Open: only Logan can decide

| # | question | recommendation | source |
|---|---|---|---|
| O1 | Scope of "cut graphite and feldspar" (owner row N14-L343). Applied narrowly: graphite and the feldspar interpreter are in no tier. Does the cut also cover the `feldspar-*` producer packs (`feldspar-stats`, `-net`, `-cad`, `-mech`, `-fea`, `-media`, ..)? | No: keep the packs. Toolchain 0.1 and 0.2 and slice 1 are built on out-of-process producers; cutting them removes `dc_op`, STEP reading and mass properties | N14-L343 |
| O2 | Licence rule N14-L345 against the spec: `feldspar-cad` and `feldspar-mech` dynamically link OCCT (LGPL-2.1); Verilator (LGPL-3.0 or Artistic-2.0) is the only engine of galena `sim` and `twin(impl)` until toolchain 0.3; the GPL harness is the product-visible engine id `simavr` | Class `simavr` `test_only` (already optional). For OCCT and Verilator choose: accept "external process or dynamic library the user installs" as not a dependency of the product, or pull the galena IR engine forward and read STEP through a permissive kernel | lithos 14.7.1, 10.3, CANON K20 |
| O3 | Legal sufficiency of GPL isolation by process boundary and separate workspace (simavr) | Ask counsel; the mechanism is in 11.13 and 14.7 | history audit 5.2 |
| O4 | Name and mark clearance: binaries, file extensions (`.cup`, `.cupp`, `.gln`, `.qz`, `.hem`, `.flu`, `.lart`), `feldspar`, `lithos` | Run a search before any publication; not done | history audit 5.3 |
| O5 | Numeric performance targets for N14-L344 (matrix kernels in quartzite, simulated time per wall second, runs per second) | Set them after the first `lithos-sim` `host` run gives a measured baseline | N14-L344 |
| O6 | Move `regolith-sym` and `regolith-network` from toolchain 0.1 to 0.2 (the 0.0.x gate itself is decided, N14-L327) | Keep both in 0.1 unless the 0.0.x gate shows 0.1 cannot close; the symbolic library is a feature Logan asked for | Q-AP-8 |
| O7 | Whether the U+T narrowing of "everything from a solver goes to a lockable artifact" and "total math in regolith, the rest in feldspar" are acceptable readings of Logan's words | Accept both; they were decided under standing delegation and never shown to him | history audit 5.4 |

### Toolchain (2026-12-13; source [toolchain_design.md](toolchain_design.md) section 8)

Not answered. The spec text of ticket PK3D574 depends on none of them: it holds the suggested default only where
the default is "no change", and says "open" elsewhere. T8 was added by ticket ~MMMJC63 (r4 design review, finding A6;
[FINDINGS.md](../spec_review/MMMJC63/FINDINGS.md)); the decisions that ticket made under delegation are section 2 D.

| # | question | suggested default (not decided) | spec text today |
|---|---|---|---|
| T1 | Speed gate: which cycle ratio of native code against gcc `-O2` hand C is acceptable for v0, and does a miss promote the `cc` backend or delay the release? | ratio 1.5 for v0, 1.2 at v0.5; a miss promotes `cc` behind the same `LIR@1 -> Obj@1` interface | no number; `cc` is a test oracle; quartzite 29.1 Stage 7 by tier says open |
| T2 | May one explicit verb fetch pinned external tools from their publishers (FPGA flow, optional `cc`, probe tool)? It reverses "lithos downloads nothing" (U-D24) for that verb | no: nothing downloads; the FPGA flow stays a manual install | no downloading verb exists (lithos 10.2 Distribution unchanged) |
| T3 | Flash: may `qz` link a probe library (probe-rs under its MIT arm) if its dependencies carry ISC, Zlib, BSD or Unicode terms, or must the probe tool stay an external process? | external, replaceable process; no licence allowance added | lithos 10.1 `qz flash`: separate process, nothing linked; 14.7.1 list unchanged |
| T4 | May ATmega328P arrive after the Thumb slice, or is AVR needed in the first slice (which would mean a user-installed avr-gcc through `cc` for a while)? | after the Thumb slice (step T3 of the note) | both native backends are v0; their order is not stated |
| T5 | Is emitted C a product feature (other architectures, users who read C, the exit path of lithos 1.6) or a test oracle only? | test oracle only | `cc` is test-only; lithos 1.6 and quartzite 29.2 mark the C exit path open |
| T6 | Should cross-host identical image bytes become a stated guarantee once the chain is first-party? | not before it is measured (gate of step T4) | not claimed (quartzite 29.3, 29.5.2 LK7, lithos 13.10) |
| T7 | Host simulation with no host C compiler makes the `LIR@1` interpreter the default `sim` engine (slower). Acceptable, with a host `cc` as an optional accelerator? | yes | provisional: quartzite 29.5.6 and lithos 10.3 `host` say the interpreter (N14-Q227, awaiting confirmation); the `cc` accelerator is not specified |
| T8 | Which process runs the `LIR@1` interpreter at `lithos test --level sim`? `lithos-sim` links no compiler (10.3, 14.2.3 R-e) and its dependency record holds no quartzite crate, but the interpreter is the quartzite crate `quartzite-lir` (N14-L405), so the `host` row of 10.3 ("in `lithos-sim`") cannot be built as the layers stand. Options: (a) `qz` hosts the interpreter and the host scheduler as a backend process and `lithos-sim` drives it over the cosim wire, fakes and plant on the `lithos-sim` side; (b) the `LIR@1` types and interpreter move to a crate outside the quartzite group that both may link (a kernel crate, or an exception row in the `sim` record for `quartzite-lir` alone); (c) `qz test --level sim` runs the whole firmware-side test and `lithos-sim` only steps the plant | (a): it keeps R-e and U-D3 as written, puts no firmware IR in the kernel, and reuses a boundary that exists (IC-COSIM); its cost is new frames for a scripted load, a scripted store and a context entry (the frame set today is master-driven `step`, `peek`, `poke`, `irq`), which is an IC-COSIM bump, and a process hop per scripted access unless frames batch. (b) is the fast path if (a) measures too slow: `quartzite-lir` depends on `regolith-diag` only, so the exception is small | not decided: 29.5.6 states the question and the recommendation; the `host` row of 10.3 points here. Kept out of slice 1: `sim` is slice 3 of [test_plan_v0.md](test_plan_v0.md) and waits for this answer |

## 2. Decided (delegated decider unless marked owner)

"Differs" marks a decision that is not the recommendation of the earlier list.

### A. Rust work

| # | question | decision | row |
|---|---|---|---|
| A1 | `regolith-elem` crate | confirmed | N14-L308 |
| A2 | `crates/<area>/<crate>/` | confirmed | N14-L309 |
| A3 | hold `regolith-sym` until IC-STRUCT freezes | confirmed | N14-L310 |
| A4 | `.grmb` authored or generated | authored; `layer_lint --model` against the `crate-graph` fence; generator is a one-time bootstrap | N14-L311 |
| A5 | temporal words; scope of N14-L226 | contextual (`require`, `expect`, `property` bodies only); N14-L226 keeps `return break continue` and drops only `loop`, `derived` (differs slightly); PEG context predicate routed | N14-L312 |
| A6 | severity vocabulary | `error`, `report`, `note` | N14-L313 |
| A7 | fixed-`report` codes | third class in 4.11 | N14-L314 |
| A8 | exit class of `T50301 custody_missing` | class 1, also `T50308 serial_uid_mismatch`; every `T503xx` named | N14-L315 |
| A9 | one mode, one code | `R00814 carry_schema_invalid`, `R25416 stat_in_bound_position` added; `R26310 proof_stale` NOT split (differs) | N14-L316 |
| A10 | "codes are obligations" | restated: a check, no ledger row | N14-L317 |
| A11 | angle | OWNER: angle stays a base dimension, `rad + dimensionless` refused; torque is energy per radian; compound kind name is empty (differs) | N14-L318 |
| A12 | absolute temperature, pressure | only `K` multiplies; pressure absolute minus absolute is a delta | N14-L319 |
| A13 | admit rule and the extra gates | folded into one rule | N14-L320 |
| A14 | `engine_hash` in `canonical_body` | stays inside; a result hash and its lock pin are per platform (differs) | N14-L321 |
| A15 | custody bytes and times | one byte string (the `self_hash` preimage); two times kept, one per object (differs) | N14-L322 |
| A16 | `Q10401` vs `R10202` | `R10202 directive_unknown` everywhere; `Q10401` retired | N14-L323 |
| A17 | `@` on another subject | `R10201 syntax_unexpected`, CST check | N14-L324 |
| A18 | v0 Gaussian variates | confirmed v0.5 | N14-L325 |
| A19 | `transition_re` | fluorite registry value with a source | N14-L326 |
| A20 | releasable step | 0.0.x internal gate added; the `sym` / `network` move is O6 | N14-L327 |
| A21 | text output | not normative; report cases compare records | N14-L328 |

### B. Spec closure and corpus

| # | question | decision | row |
|---|---|---|---|
| B1 | `x.assume(T, ..)` is a check | confirmed | N14-Q171 |
| B2 | stack-guard hit | v0 routes it through 23.5 case (b) or (c); fault stack and reserve are v0.5 | N14-Q172 |
| B3 | DMA ring half | RTA obligation `Q34511 ring_hold_exceeds_half_period`; no release call (differs) | N14-Q173 |
| B4 | split read-modify-write | `Q34134 shared_rmw_split` | N14-Q174 |
| B5 | `panic_sites: 0` | `premise_sites` counted apart | N14-Q175 |
| B6 | `Q34123 error_dropped_on_return` | `orelse {}` only | N14-Q176 |
| B7 | modules | v0: one file one module, all public; `pub` and the rest v0.5 with three codes | N14-Q177 |
| B8 | DMA enabled flags | derived from the take, `TE` always on, nothing spelled (differs) | N14-Q178 |
| B9 | witness field names | the registry template placeholders; no table column (differs) | N14-Q179 |
| B10 | `sections([..])`, const `tf` | elements are `tf` sections checked by exact product, `Q26416 filter_sections_mismatch`; `tf<z, ts: d>(num:, den:)` (differs) | N14-Q180 |
| B11 | heat-path temperature set | `temp_op` confirmed; optional `over <band>`; `ua` `valid.temp` | N14-H50 |
| B12 | `Dynamics@1` base | one CANON K44 row; `inertia_about` | N14-M229 |
| B13 | `within(eps)` on `vec` / `mat` | per component | N14-M222 |
| B14 | one action per step | disjoint guards, `G70110 device_model_guard_overlap` | N14-M223 |
| B15 | unused FSM codes | lower to reset, printed | N14-M224 |
| B16 | `Interface@1` reserved fields | reserved | N14-M225 |
| B17 | `bus_proto` time base | `.pin_level` or `.on_chip` | N14-M226 |
| B18 | `speed_sync` | `speed_mismatch: <band>` | N14-F57 |
| B19 | fatigue cycle range | `valid: { cycles }` | N14-H51 |
| B20 | `.floor` | added to galena (quartzite 8.1 had it) | N14-M227 |
| B21 | regmap range on a multi-word field | refused, `G70111 regfield_range_multiword` | N14-M228 |
| B22 | `theta_jp` basis | `basis: .guaranteed \| .typ` | N14-C101 |
| B23 | `SatFace`, one PWM channel, `pct` | as recommended | N14-L342 |
| B24 | raw byte transmit | `tx.write`, `tx.write_all` | N14-Q181 |
| B25 | Q661 Blinky | amended | N14-L330 |
| B26 | member source set | every file of the extension under the member | N14-L329 |
| B27 | proto face name, visibility | NAME; workspace-wide through `use` | N14-C94 |
| B28 | two boards named `sensor_board` | no rename; one sentence in 7.19 (differs) | N14-C95 |
| B29 | regulator input current in v0 | confirmed | N14-C96 |
| B30 | pin-pair spelling | `pins: (a, b)` confirmed | N14-C97 |
| B31 | `C50103 internal_node_split` | split | N14-C98 |
| B32 | I2C mode | `.sm \| .fm \| .fm_plus` | N14-C99 |
| B33 | unchecked cuprite rules | none enters v0; three head the v0.5 list (differs) | N14-C100 |

### D. Toolchain contracts (r4 design review, ticket ~MMMJC63)

| # | question | decision | row |
|---|---|---|---|
| D1 | exact `LIR@1` text, typed definitions, trace text | 29.5.7 grammar and canonical layout; `script_end`; LV15 | N14-Q230 |
| D2 | how startup reads layout facts; block copy before helpers exist | linker-defined `__lk.*` symbols (LK8, LV14), `bound .. extent`, inline init loops, `reset` RAM mode | N14-Q231 |
| D3 | `Obj@1` and annotation gaps and encoding | `unit`, `context` added; no `ranges[]` in v0; canonical JSON | N14-Q232 |
| D4 | floats in the first interpreter; MC1 feasibility | integers first, floats at S3; MC1 bounded sampling plus sourced vectors | N14-Q233 |
| D5 | the LI5 emulator | first-party, test-only `quartzite-emu` over the `mc` table | N14-Q234 |
| D6 | where IC-LIR and IC-OBJ live; their signatures | `quartzite-lir`, `quartzite-obj`; Rust blocks in lithos 14.4 | N14-L405 |
| D7 | IC-SOLVE signatures | block in lithos 4.10 | N14-L406 |
| D8 | toolchain corpus home and case forms | `conformance/quartzite/_toolchain/` | N14-L407 |
| D9 | startup unit identity, one `@` name space, the unit a whole-build refusal names, trap sites, LV7 against LV10, `space_bits` (ticket ~ST200V7) | unit named `startup`; names defined once (LV13); `site #<n>` on every trapping operation | N14-Q235 |
| D10 | `Obj@1` offset base, bound row, `end` kinds, `arch` (ticket ~ST200V7) | offsets from the function's section; bound on the block's first row; `thumbv7em` | N14-Q236 |
| D11 | `mc` operand values, Thumb relocation kinds and pad (ticket ~ST200V7) | encoding field values, unscaled; `abs32`, `bl`; `nop` pad | N14-Q237 |
| D12 | stage 9 defect granularity, image form, trusted row names (ticket ~ST200V7) | one defect per run, instruction or function; new AN7; no cascade into AN4, AN6 | N14-Q238, N14-L409 |
| D13 | how `StartupSpec` is read; what the emulator prints (ticket ~ST200V7) | first vector slot names the generated reset function; `entry` is called after init | N14-Q239 |

### C. Examples

| # | question | decision | row |
|---|---|---|---|
| C1 | starter fixtures | conformance fixtures, one ticket per product | N14-L341 |
| C2 | UART echo, PID | unblocked by N14-Q181 and N14-L342; to be written | N14-L341 |

### Gaps found while writing the corpus

| source | point | decision | row |
|---|---|---|---|
| 1F6TDBN G1 | `verb` list | every 10.1 verb | N14-L331 |
| 1F6TDBN G2, G3 | span-less diagnostics; manifest spans | `at = "none"`; key or line | N14-L332 |
| 1F6TDBN G4 | `M00109 lock_busy` fixture | `hold_lock = true` | N14-L333 |
| 1F6TDBN G5 | `M00117` with `M00101` | `M00117 package_version_unresolved` only | N14-L334 |
| 1F6TDBN G6 | private key file | PEM PKCS#8, found by content | N14-L335 |
| 1F6TDBN G7, G8 | hash fixtures; producer fixture | `fixture_build`; `_fixtures/producer_min/` | N14-L336 |
| 1F6TDBN G9 | unqualified release cases | a full qualified case counts | N14-L337 |
| 1F6TDBN D1, D2 | differential fixtures, lock lines | stubs until `a/` passes; `prep = ["init"]` | N14-L338 |
| 1F6TDBN D3, D4 | rename set, variant | own declarations only; `qz_g1_rename`; `build` alone | N14-L339 |
| 1F6TDBN D5, D6 | artifacts, edit (b) | published carry bodies; inline claim rows only | N14-L340 |
| C2NSS8F 21, 22 | `Q10339`, `atomic`, `Q20308`, `Q20315`, `Q34116` | tree check; `atomic` nameless (registry change routed: it broke 3 grammar seeds); Q codes win the token; v0 case for `Q34116 lock_order_cycle` | N14-Q182 |
| cuprite DEFECTS D17..D21 | `C53814` rule, `gain: 20`, field `cal`, pair values | deglitch plus turn-off delay, level-independent; 7.3 stands; `cal` renamed `csa_cal`; pair value kept | N14-C103 |
| AE2096H U1..U6, U8..U10 | cuprite corpus points | `[[unproved]]`, `drive_pwl`, spans, empty `rail` body, `tier` | N14-C102 |

## 3. Routed work (no owner decision needed)

- Blocking the cuprite BLDC cases: 7.3b must print the fixture facets `drv8323rs`, `fet_40v_2m5`, `stm32g4`, `drv8323rh`, `drv8323`, `fet_40v_onepoint` (AE2096H U11), and 7.21 needs one worked `bus` fence (U7).
- `tools/`: lint and grammar changes listed in [AFFECTED.md](../spec_review/D5YA5NX/AFFECTED.md); the PEG context predicate for the temporal layer (N14-L312).
- Grammar gate findings (`tools/grammar`, N14-L307): no postfix `?` in `logic`; corpus inputs the PEG refuses (`hardened if`, `bound .. benign(..)`, `+|=` in `lock`, filter `state` clauses, `anytime .. step budget`, `mux .. shared`); see `docs/spec_review/QCF4TWP/indep_results.md`.
- AP08JPE routed edits: 4.11 R10102 words, 4.6 `Waiver.when`, `lithos/00_README.md` reading order, `R26338 dynamics_hand_unlinked` code-list home, `Marker::Affinity` in 4.10, quartzite G.1b timed-block spelling.
- J970NWZ: lithos 3.7 notes (N6, N9), galena corpus (G30204 card, `esc_f_bus` fixture, a refuse case), F1 `f_sck_max` re-derivation.
- 2GJAT8A: crate changes for N14-L282..L296 and the corpus vector copies under `conformance/lithos/`.
- XH6SC52: gap1 D4, D5 fixtures, D18 `rot3` example, gap2 D6 cards, D9, D10 preludes.
- PHFFRPS: lithos 10.1 First errors rows for six cuprite codes, lithos 1.7 starter files, a second complete board.
- 5E5KJS4: quartzite startup config of `as <row> pull(..)`; board_study re-checks of nine boards.
- Crates: `regolith-units` (torque dimension, `K` in multiplicative position, empty compound kind name), `regolith-diag` (severity, the fixed-`report` class, exit classes, the new codes), `regolith-obligation` (`admit()`).
