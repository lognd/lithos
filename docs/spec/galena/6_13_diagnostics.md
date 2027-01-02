# 6.13 Diagnostics

Status: current

Up: [galena, chapter 6](README.md) | Prev: [6.12 Bugs it prevents](6_12_bugs_it_prevents.md) | Next: [6.14 Evidence and prior art](6_14_evidence_and_prior_art.md)

galena refusals are the `G` block of the family registry, `G<stage><family><seq>`, numbered under CANON K30 and final; every code is cited `<code> <slug>` at every mention, never bare (CANON K13). A waiver names the slug. Every check ends in one of three outcomes: `refuted(witness)` (a trace or a path), `proved` (the check finished and passed; its grade says how strong: a bounded pass is `proved` at grade `estimated` with its depth, and grade `exact` needs a certificate the kernel rechecks, CANON K9), or `unproved: <what is missing>`; silence is never an outcome. Stage 1 (parse) is the family `R1xxxx` block (syntax, retired spellings); galena's one stage 1 code is the tier gate `G10001 construct_outside_tier`, below.

Columns:
- **Template**: the rendered message; `<..>` are the fields the diagnostic fills; the primary span is the construct named first. Diagnostics stream as `"v": 1` JSON objects with a `severity` field (`lithos check --format json`).
- **Severity**: `error, not waivable`; `error, counted waiver` (a waiver is legal and counts as lithos 4.6 states: a waiver whose code no longer fires is itself an error); `report` (printed, does not block). Width, parse and `require` codes are never waivable.
- **Layer**: the emitting stage and check; for a code owned by another product the emitting role (CANON K3 emitter rule: the prover or reader role galena fills, or the kernel ledger join).
- **Section**: the galena section whose rule the code enforces.
- **Card**: the conformance case id. The case lives at `conformance/galena/<code>_<slug>/` when galena emits the code and at `conformance/<directory of the code's letter>/<code>_<slug>/` (lithos 11.11, directory rule 2) when the kernel, the runner or an adapter emits it with a galena subject, with the suffix `__galena` only when another product already cases the code (decision GA-32). Cards A1-A21, A23-A34, A36-A98 and A114 are written out (A22 is not assigned) (A35 is withdrawn, decision N14-L46) in [cards/CARDS.md](cards/CARDS.md) (bug class, evidence, naive source, expected `<code> <slug>` with layer and span, corrected source, test stanza); cards A99-A113 and A115 use the three-line form (rule sentence from the Template and Section columns, one refusing line, one fixing line) with the same `expect.toml` fields.
- **Words**: a code whose template or section carries a closed word list (the outcome words of `G70301 safe_off_unproved`, below; the two ends of `G30112 reset_entry_count`, `n = 0` and `n >= 2`) has one full conformance case per word: one may be the unqualified case, each other is `<code>_<slug>__<word>` (lithos 11.11, directory rule 3), and a case of a word that has a witness field checks it (decisions GA-63, GA-66). A code never carries two fix rules: where a template named several causes or notes with different fix-its, each is its own code (decision GA-66, CANON K30 rule 7).

## Stage 1: tier gate

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G10001 construct_outside_tier` | `<construct>` at `<site>` belongs to tier `<tier>`; this compiler implements `<tier0>`. Remove the construct, or move the workspace to a toolchain whose galena tier admits it | error, not waivable | galena stage 1 (parse; decision Q153, as `C10001 construct_outside_tier` and `F10001 construct_outside_tier`) | 6.15 | A98 |

## Stage 2: names, kinds, types, parameters

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `R20201 name_unresolved` | name `<name>` is not declared in this scope | error, not waivable | kernel stage 2 (names); emitter kernel | 6.2, 6.3 | A38 |
| `G20102 missing_width_kind` | parameter `<p>` bears a width and has no width kind; write `pos` or `nat` | error, not waivable | galena stage 2 (kinds) | 6.2 | A39 |
| `G20301 param_domain_unbounded` | parameter `<p>` is used in a width or count and has no finite `where` domain; write `where <p> in a..=b` | error, not waivable | galena stage 2 (parameter domains) | 6.2 | A40 |
| `G20302 param_domain_unchecked` | parameter domain of `<module>` (`<n>` bodies; widest parameter `<p>`) exceeds `elab_steps` `<bound>` and the interval engine cannot prove the check at `<site>`; narrow the domain with `where <p> in a..=b`, or raise `policy { elab_steps: n }` | error, not waivable | galena stage 2 (parameter domains) | 6.2 | A114 |
| `G22105 width_for_param` | `<type>` is not representable at `<p> = <v>`; or `unproved: timeout` within `solver_steps`, narrow the domain of `<p>` | error, not waivable | galena stage 2 (parameter domains) | 6.2 | A41 |
| `G20401 model_type_in_impl` | model-only type `<T>` used in an impl body | error, not waivable | galena stage 2 (model types) | 6.4 | A42 |
| `G20402 assume_in_impl` | `assume` outside a `property` block | error, not waivable | galena stage 2 (properties) | 6.5 | A43 |
| `G20501 port_unbound` | input port `<port>` of `inst <u>` (`<module>`) is not bound; bind it by name, `<port>: <expr>` | error, not waivable | galena stage 2 (inst binding) | 6.3 | A99 |
| `G20502 elab_arg_missing` | `inst <u>`: elaboration parameter `<p>` of `<module>` has no argument and no inference rule; write `#(<p>: <value>)` | error, not waivable | galena stage 2 (inst binding) | 6.3 | A100 |
| `G20503 binding_positional` | positional binding `<expr>` on `inst <u>`; name the port, `<port>: <expr>` (only the first data argument of a crossing primitive is positional) | error, not waivable | galena stage 2 (inst binding) | 6.3, 6.7 | A101 |
| `G20504 binding_duplicate` | port `<port>` of `inst <u>` is bound twice (at `<site1>` and `<site2>`); keep one | error, not waivable | galena stage 2 (inst binding) | 6.3 | A102 |
| `G22101 width_overflow` | `<expr>`: `<from>` does not fit `<to>`; fix-it `.to(<to>, <overflow>)` | error, not waivable | galena stage 2 (widths) | 6.2 | A44 |
| `G22102 sign_mismatch` | operands `<a>: <Ta>` and `<b>: <Tb>` differ in signedness; write `<unsigned operand>.to_signed()` | error, not waivable | galena stage 2 (widths) | 6.2 | A45 |
| `G22103 literal_into_encoding` | literal into encoded type `<T>`; write `<enc>.encode(<v>)`, a declared constant or `.reset_value()` | error, not waivable | galena stage 2 (encodings) | 6.2 | A46 |
| `G22106 index_range_mismatch` | index `<i>: <range>` does not match array length `<n>`; index with `int<0..=<n>-1>`, or `u<w>` with `2^w == <n>` | error, not waivable | galena stage 2 (arrays) | 6.2 | A47 |
| `G22107 bool_compared` | `==` or `!=` between `bool` `<a>` and a literal; write `<a>` or `not <a>` (two `bool` signals compare with `!=` and `==`) | error, not waivable | galena stage 2 (types) | 6.2 | A48 |
| `G22201 stage_mismatch` | pipe stage `<s>` reads `<x>` produced at stage `<k>` | error, not waivable | galena stage 2 (pipes) | 6.6 | A49 |
| `G22202 latency_mismatch` | declared latency `<n>` of `<pipe>` differs from the derived latency `<m>` | error, not waivable | galena stage 2 (pipes) | 6.6 | A50 |
| `G22203 pipe_ii_conflict` | `<pipe>` has `ii 0`, or resource `<r>` is used at stages `<a>` and `<b>`, closer than `ii = <n>` cycles (decision N14-L680) | error, not waivable | galena stage 2 (pipes) | 6.6 | N14-L680 |
| `G22204 pipe_stage_out_of_range` | stage index `<s>` in `<pipe>` is outside `0..=<latency>`, or output `<y>` has no stage index (decision N14-L680) | error, not waivable | galena stage 2 (pipes) | 6.6 | N14-L680 |
| `G22301 fixed_point_rounding_missing` | narrowing `<expr>.to(<q>, ..)` names no round mode; write `.trunc` or `.round_half_even` | error, not waivable | galena stage 2 (types) | 6.2 (fixed point) | A1 |
| `G22302 turn_mixed_with_int` | integer `<v>` mixed into binary angle `<turn>`; operands must be angle-typed | error, not waivable | galena stage 2 (types) | 6.2 (angles) | A2 |
| `G22303 spi_rate_exceeds_facet` | `f_sck: <f>` exceeds facet `f_sck_max.lo` `<fmax>`, gives `k = <k> <= s_sync`, or leaves a capture half period shorter than the bound of 6.11.1.6 (at stage 8: with the listed `t_in` `<t_in>`); largest legal `f_sck` is `<f_ok>` | error, not waivable | galena stage 2 (`std.spi_adc` parameters against the cuprite facets); re-read at stage 8 with the build's listed `t_in` once an `impl_result` exists (6.11.1.6) | 6.7, 6.11.1.6 | A3 |
| `G22304 adc_sequential_sampling` | facet of `<part>` has `sampling: .sequential`: one trigger cannot place `<N>` acquisitions in one K2 window; use a simultaneous-sampling part | error, not waivable | galena stage 2 | 6.11.1.6 | A113 |
| `G22305 debounce_time_nonpositive` | `debounce(<t>)` at `<site>`: `<t>` is zero or negative, so the filter would vanish; write a positive time | error, not waivable | galena stage 2 (store modes) | 6.3 | N14-L701 |
| `T20202 commit_point_missing` | field `<f>` is read by periodic consumer `<c>` with no `commit at`; fix-it `commit at <event>` | error, not waivable | galena stage 2 (commit holds; cross-product rule, CANON K25) | 6.8 | A21 |

## Stage 3: domains, resets, crossings, events, commit groups

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G30101 domain_crossing` | `<signal>` at `<d1>` used at `<d2>` without a crossing primitive; move the logic into `<d1>`, or cross with `ff_sync` (a `bool`), `gray_sync`, `handshake` or `async_fifo` | error; a two-domain signature is accepted only on a `crossing module` with a counted waiver on its declaration | galena stage 3 (domains) | 6.2, 6.7 | A51 |
| `G30102 reset_domain_crossing` | reset `<r>` of `<d1>` applied in `<d2>` without `reset_sync`; cross the reset with `reset_sync` | error, not waivable | galena stage 3 (resets) | 6.7 | GA-66 |
| `G30103 protocol_split_crossing` | faces of proto `<p>` cross separately; a proto crosses as a unit (`handshake`, `async_fifo`) | error, not waivable | galena stage 3 (protocol crossings) | 6.5, 6.7 | A53 |
| `G30104 wave_two_domains` | wave `<w>` spans domains `<d1>` and `<d2>` | error, not waivable | galena stage 3 (waves) | 6.5 | A54 |
| `G30105 property_two_domains` | property `<p>` reads `<d1>` and `<d2>` | error, not waivable | galena stage 3 (properties) | 6.5 | A55 |
| `G30106 async_sources_combined` | async sources `<a>` and `<b>` combined before synchronization; pass each through `ff_sync` first, then combine | error, not waivable | galena stage 3 (domains) | 6.2 | A56 |
| `G30107 reset_group_root_mismatch` | reset group `<g>` members have roots `<r1>` and `<r2>` | error, not waivable | galena stage 3 (resets) | 6.7 | A57 |
| `G30108 pin_as_clock` | data field `<f>` bound to clock `<d>`; oversample it with `f_sys >= 4 * f_pin` | error, not waivable | galena stage 3 (clocks) | 6.7 | A58 |
| `G30109 inst_domain_missing` | file-level `inst <i>` in a fabric with several domains states no `on <d>`; write `on <d>` after the port list | error, not waivable | galena stage 3 (domains) | 6.3 | A59 |
| `G30110 reset_group_splits_handshake` | reset `<r>` reaches one side of `<handshake, pulse_sync or async_fifo with reset: group> <h>` only; put both resets in one `reset_group` (for `async_fifo`, or use `reset: write_side`) | error, not waivable | galena stage 3 (resets) | 6.7 | A60 |
| `G30111 shared_second_writer` | `shared <x>` has a second writer at `<site>` (first at `<site>`); give each writer its own `shared` | error, not waivable | galena stage 3 (domains) | 6.3 | A111 |
| `G30112 reset_entry_count` | domain `<d>` has `<n>` `reset:` entries with `sync: <d>` (exactly one is required); add or remove the fabric `reset:` entry (split from `G30102 reset_domain_crossing`, decision GA-66) | error, not waivable | galena stage 3 (resets) | 6.7 | A52 |
| `G30201 sync_stages_unsafe` | `stages: <n>` below 2 on `<primitive>` | error, not waivable | galena stage 3 (synchronizers) | 6.7 | A61 |
| `G30202 pulse_spacing_unsafe` | `pulse_sync <p>`: source pulses may be `<k>` cycles apart, below `k_min = <k_min>`, and no `min_gap >= k_min` is written (or `min_gap: <m>` is below `k_min`) | error, not waivable | galena stage 3 (synchronizers) | 6.7 | A97 |
| `G30203 sync_source_unregistered` | data argument `<expr>` of `<primitive>` is not a register output: combinational logic `<node>` lies before the first stage; hold `<expr>` in a `state` of `<src>` and cross that | error, not waivable | galena stage 3 (synchronizers) | 6.7 | A103 |
| `G30204 sync_hold_short` | `ff_sync <x>` from `<src>` to `<dst>`: a value may be held `<k>` source cycles, below `k_hold = <k_hold>`, and no `min_hold >= k_hold` is written (or `min_hold: <m>` is below `k_hold`); hold the value longer, write `min_hold: <k_hold> * 1cycles`, or cross with `pulse_sync` or `handshake` | error, not waivable | galena stage 3 (synchronizers) | 6.7 | A104 |
| `G30205 gray_not_single_step` | `gray_sync` input `<g>` is assigned by `<expr>` at `<site>`, which can change more than one bit; assign it only by `.next()`, `.prev()`, a hold or its reset, or cross the count with `handshake` | error, not waivable | galena stage 3 (synchronizers) | 6.7 | A105 |
| `G30206 sync_reconvergence` | `ff_sync` outputs `<a>` and `<b>`, both from `<src>`, meet at `<node>`; cross them as one value with `gray_sync`, `handshake` or `async_fifo` | error, counted waiver | galena stage 3 (synchronizers) | 6.7 | A106 |
| `G30207 reset_stretch_zero` | `power_on` reset of `<domain>` has `stretch: 0cycles`; the default is `1cycle`; write `stretch: 1cycle` or more (decision N14-L675) | error, not waivable | galena stage 3 (resets) | 6.7 | N14-L675 |
| `G30302 event_from_uncommitted` | event derived from `<cnt> == <reg>` where `<reg>` is writable without `commit at` | error, not waivable | galena stage 3 (events) | 6.3, 6.7 | A4 |
| `G30303 commit_group_split_domains` | commit group `<g>` names events `<e1>` and `<e2>`, or has fields written from `<d1>` and `<d2>`; one event and one write domain per group | error, not waivable | galena stage 3 (commit groups) | 6.8 | A5 |

## Stage 4: state machines and combinational structure

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G40101 match_overlap` | arms `<a>` and `<b>` of `match <x>` overlap at `<value>` | error; a counted waiver accepts only the outcome `unproved: timeout`, never a refutation | galena stage 4 (match) | 6.3 | A62 |
| `G40102 match_not_exhaustive` | `match <x>` does not cover `<value>`; add an arm for it | error; a counted waiver accepts only the outcome `unproved: timeout`, never a refutation | galena stage 4 (match) | 6.3 | A63 |
| `G40201 unreachable_state` | state `<s>` of `<machine>` is unreachable | report under `std.policy`; error when no parameter value makes the state reachable; a counted waiver with `when: <param predicate>` accepts the state as unreachable for those parameter values only (6.3), never the all-values error | galena stage 4 (reachability) | 6.3 | A64 |
| `G40301 comb_cycle` | combinational cycle through `<nodes>` (no `state` on it); hold `<node>` in a `state` | error, not waivable | galena stage 4 (combinational structure) | 6.3 | A107 |
| `G40302 comb_path_unassigned` | `<wire or out port>` is not assigned on the path `<path>`, or is read there before its assignment; assign it on every path, or make it a `state` if it must keep its value | error, not waivable | galena stage 4 (combinational structure) | 6.3 | A108 |

## Stage 5: structural timing and I/O

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G50101 comb_depth_exceeded` | combinational depth `<n>` on `<path>` exceeds `<limit>`; fix-it `<stage or register>` | error, counted waiver | galena stage 5 (structural timing; v0.5, a `pipe` `depth <=` clause) | 6.6 | A65 |
| `G50201 relax_unproved` | `require multicycle(.., <n>cycles) when <en>` not proved: `<witness or missing term>` | error, not waivable | galena stage 5 (multicycle claim) | 6.7 | A66 |
| `G50301 solver_step_overrun` | `latency(<schedule>) = <n>` exceeds `ts.cycles_in(<d>, .down) = <m>` | error, not waivable | galena stage 5 (solver lowering budget) | 6.4 (plant solvers) | A6 |
| `G50401 output_unregistered` | pin-bound output `<port>` is driven by combinational logic `<node>`; assign it from a `state` (`state r: T = <off value>; r = <expr>; <port> = r;`) | error, counted waiver | galena stage 5 (I/O rules) | 6.10 | A7 |

## Stage 6: requirements, tests, memories, ranges, solver lowering

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G60101 require_failed` | `require <name>` refuted: `<witness>` (or an immediate `assert` failed) | error, not waivable | galena stage 6 (requirements) | 6.9 | A67 |
| `G60102 test_clock_reset_undriven` | test `<t>` drives no clock or reset for `<d>` and the fabric gives no runner default; name the domain the test runs on | error, not waivable | galena stage 6 (tests) | 6.9 | A68 |
| `G60201 fifo_depth_not_pow2` | `async_fifo` depth `<n>` is not a power of 2 | error, not waivable | galena stage 6 (FIFOs) | 6.7 | A69 |
| `G60202 on_full_policy_missing` | bounded buffer `<q>` names no `on_full` policy under `transfer.on_full: explicit`; add `drop(count: <x>)`, `block` or `overwrite_oldest` | error, not waivable | galena stage 6 | 6.3 | A112 |
| `G60301 read_during_write_across_domains` | memory `<m>` read and written from `<d1>` and `<d2>` with an assumed read-during-write result; only `read_during_write .refused` | error, not waivable | galena stage 6 (memories) | 6.3 | A70 |
| `G60302 read_during_write_missing` | memory `<m>` states no `read_during_write` | error, not waivable | galena stage 6 (memories) | 6.3 | A71 |
| `G60303 mem_init_length_mismatch` | `mem <m>` `init` has `<k>` entries, the memory has `<n>`; write exactly `<n>` entries (or fix the file `<path>`) | error, not waivable | galena stage 6 (memories) | 6.3 | N14-L702 |
| `G60304 mem_init_value_out_of_range` | `mem <m>` `init` entry `<i>` is `<v>`, outside `<T>` (`<lo>..=<hi>`); write a literal inside the range | error, not waivable | galena stage 6 (memories) | 6.3 | N14-L702 |
| `G60401 range_unprovable` | range of `<signal>` not provable; sufficient width `<q>` (or `unprovable at any width <= 64`) | error, not waivable | galena stage 6 (interval widths, CANON K27) | 6.2, 6.4 (plant solvers) | A8 |
| `G60402 step_too_coarse` | carrier period / ts = `<N>` < 10 | error, counted waiver (the waiver adds a `delay` term) | galena stage 6 (solver lowering, carrier/step ratio) | 6.4 (plant solvers) | A9 |
| `G60404 capture_overflow_unhandled` | overflow event of `capture <c>` is unconnected | error, not waivable | galena stage 6 (edge capture) | 6.11.1.9 | A10 |

## Stage 7: refinement, intent, register maps, profiles, safe off, prover roles

The witness keys of a galena prover code are those of its case's `witness` (cards A15, A16, A17); the template below is the message.

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G70101 refines_counterexample` | `<module>.refines` refuted at `<test or trace>, cycle <k>`: impl step `<a> -> <b>`, enabled action `<act>` not taken | error, not waivable | galena stage 7 (refinement) | 6.4 | A72, A25 |
| `G70102 action_uncovered` | action `<module>.model.<act>` fired by no test (`unproved: missing_evidence`) | error, counted waiver | galena stage 7 (coverage) | 6.4, 6.9 | A73 |
| `G70103 model_required` | `<module>` exports `<regmap\|proto\|carry>` and has no `model`; add `model { .. }` and `impl refines model map { .. } { .. }` | error, not waivable | galena stage 7 (intent) | 6.4 | A74 |
| `G70104 memmap_overlap` | `<a>` and `<b>` overlap at `<range>` | error, not waivable | galena stage 7 (memory map) | 6.8 | A75 |
| `G70105 todo_at_release` | `todo` at `<site>` in a release build | error, not waivable | galena stage 7 (release) | 6.4 | A76 |
| `G70106 memmap_out_of_range` | `<block>` at `<base>` + `<size>` exceeds the `<bus>` address width `<w>` | error, not waivable | galena stage 7 (memory map) | 6.8 | A77 |
| `G70107 regfield_access_misuse` | field `<f>` (`<access>`) used as `<use>` | error, not waivable | galena stage 7 (register map) | 6.8 | A78 |
| `G70108 regfield_access_reserved` | access word `<w>` on soft-block field `<f>` has no galena lowering | error, not waivable | galena stage 7 (register map) | 6.8 | A79 |
| `G70109 model_reads_impl` | `<action, guard or commit>` reads `<signal>`, which depends on impl state through `<inst>.<port>`; read a signal with a model source (an input, a field, or an `inst` output that does not depend on an impl-bound input of that instance, the dependence read from the instance's `model`) | error, not waivable | galena stage 7 (intent) | 6.4 | A109 |
| `G70110 device_model_guard_overlap` | actions `<a>` and `<b>` of a module that exports `device_model` are both enabled at `<state>`; make the guards disjoint (decision N14-M223) | error, not waivable | galena stage 7 (intent) | 6.4 | N14-M223 |
| `G70111 regfield_range_multiword` | regmap field `<f>` is wider than one bus word and carries an `in a..=b` range; remove the range or narrow the field (decision N14-M228) | error, not waivable | galena stage 7 (register map) | 6.8 | N14-M228 |
| `G70112 regfield_offset_invalid` | field `<f>` at offset `<o>` is misaligned or not a multiple of the stride `<s>` (decision N14-L684) | error, not waivable | galena stage 7 (register map) | 6.8 | N14-L684 |
| `G70113 memmap_misaligned` | `<block>` base `<base>` or size `<size>` is not aligned to the `<w>`-bit bus word (decision N14-L684) | error, not waivable | galena stage 7 (memory map) | 6.8 | N14-L684 |
| `G70201 rig_logic_in_release` | release image `<top>` contains rig logic `<inst>` (`profile test_rig` only) | error, not waivable | galena stage 7 (build profiles) | 6.9 | A11 |
| `G70301 safe_off_unproved` | outputs of `<module>` not proved at `off` while disabled, in reset or tripped: the off-proof is `<outcome>`, `refuted(<witness>)` or `unproved: <reason>` (decisions GA-62, GA-66) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.10, 6.11.1.3, 6.11.1.4 | GA-62 |
| `G70302 trip_reset_missing` | `<field or state>` in the duty cone of `<bridge>` is not `reset_on <wd>.trip`; add `reset_on <wd>.trip` | error, not waivable | galena stage 7 (trip reset cone) | 6.11.1.5 | A13 |
| `G70303 state_runs_while_off` | `<state>` (a FIFO or `handshake`: its instance, node or `let` name) in the duty cone of `<bridge>` is not at its reset value after an edge at which `<wd>.trip` is high or `enable` is not `.enabled` (witness `<state and inputs>`); hold it at its reset value in the module's hold branch, or remove a FIFO or `handshake` from the cone (6.11.1.5: one moved upstream of the module's input ports is checked by neither code) | error, not waivable | galena stage 7 (trip reset cone) | 6.11.1.5 | A110 |
| `G70304 off_level_literal` | `std.half_bridge#(off_level: <literal>)` of `<module>` differs from the `off:` level of the gate net its outputs bind; write the net's level, it is a binding, not a choice (6.10, 6.11.1.3) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.10, 6.11.1.3 | GA-66 |
| `G70305 idle_level_literal` | `std.heartbeat_watchdog#(idle_level: <literal>)` of `<module>` differs from the pull of the beat net; write the net's pulled level (6.11.1.4) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.10, 6.11.1.4 | GA-66 |
| `G70306 enable_field_missing` | `<module>` has a bridge whose PWM is RTL and its regmap has no `enable: Enable` field; add `enable: Enable rw = .disabled commit at <carrier event> reset_on <wd>.trip;` and bind `enable: regs.enable == .enabled` (6.8, 6.11.1.4) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.8, 6.10, 6.11.1.4 | A12 |
| `G70307 enable_not_reset_on_trip` | the `enable` field of `<module>` does not name its watchdog's `trip` in `reset_on`; add `reset_on <wd>.trip` (6.8, 6.11.1.4) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.8, 6.10, 6.11.1.4 | GA-66 |
| `G70308 kill_not_trip` | a `std.half_bridge` of `<module>` takes `kill:` from `<expr>`, not from its watchdog's `trip`; bind `kill: <wd>.trip` (6.9, `panic_path`; 6.11.3 step 6) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.9, 6.10, 6.11.3 | GA-66 |
| `G70309 heartbeat_ports` | `<module>` declares `<n>` ports with `role: .heartbeat` (two or more); keep one heartbeat port per bridge module (6.10) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.10, 6.11.1.2 | GA-66 |
| `G70310 beat_source` | the `beat:` of the `std.heartbeat_watchdog` of `<module>` is `<expr>`, not its heartbeat port; bind `beat:` to the port marked `{ role: .heartbeat }` (6.10) | error, not waivable | galena stage 7 (safe off, CANON K37) | 6.10, 6.11.1.4 | GA-66 |
| `G70311 duty_cone_leaf_unchecked` | release build of `<top>`: `<inst>` in the duty cone of `<bridge>` is a leaf wrapped without a model, so its safe-off behaviour is unchecked; give the module a `model` (6.4), so the cone walk enters it (a check build prints the same finding as `duty_cone_unchecked: <inst> (no_model)` at `report`, 6.9; decisions GA-65, GA-67) | error, not waivable | galena stage 7 (release gate, CANON K37) | 6.9, 6.11.1.5 | GA-67 |
| `C53701 current_sampled_early` | K2 `duty_max` row of `<chain>` refuted: window `<w>` < `t_valid.hi + t_sample.hi` = `<need>` at duty `<d>` | error, not waivable | galena stage 7, prover of the CANON K2 row when PWM is RTL (cuprite-owned code, CANON K3) | 6.11.1.2 | A15 |
| `C53703 dead_time_short` | K6b `dead_time` row of `<bridge>` refuted: `t_dead_ctl.lo + t_dead_drv.lo` = `<lhs>` < `<rhs>` | error, not waivable | galena stage 7, prover of the CANON K6b row when PWM is RTL (cuprite-owned code) | 6.11.1.3 | A16 |
| `C53807 panic_path_slow` | CU-B2 row 1 refuted: `<inequality>` fails (`wd.t_trip` = `<band>`) | error, not waivable | galena stage 7, prover of CU-B2 row 1 when PWM is RTL (cuprite-owned code, CANON K37) | 6.11.1.2 | A17 |
| `C53706 sense_fact_restated` | `<field>` of `SenseChain` `<chain>` authored by a reader; read the carry | error, not waivable | galena stage 7, reader role (cuprite-owned code, CANON K3) | 6.11.1.2, 6.11.1.6 | A80 |
| `C53710 driver_setting_restated` | `<field>` of `DriverConfig@1` `<part>` authored by a reader; read the carry | error, not waivable | galena stage 7, reader role (cuprite-owned code, CANON K3) | 6.11.1.3 | A81 |

## Stage 8: implementation result

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G80101 impl_timing_failed` | `require <name>` (or the derived claim) over `timing.<fact>(<d>)` refuted by pinned `impl_result` `<hash>`: `<path>` slack `<s>` against `<row of the Path check>`; shorten or re-register the path; for Path check rows 4 to 7 the remedies of 6.9 apply | error, not waivable | galena stage 8 (implementation result) | 6.9 | A82 |
| `G80102 impl_result_stale` | `impl_result` `<hash>` no longer matches the source; `impl` falls back to `est` | error, not waivable | galena stage 8 (implementation result) | 6.9 | A83 |
| `G80103 impl_flow_failed` | engine `<engine>` of the flow exited `<n>`: `<last error line>`; no `impl_result` was written; for a gate register that cannot be packed, bind the gate output to a pin whose IO cell has an output register; otherwise reduce the design or change the `seed:` | error, not waivable | galena stage 8 (implementation result) | 6.7, 6.9 | A115 |

## Stage 9: target kit and constraints

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `G90101 target_cannot_honor` | kit `<kit>` lacks `<primitive or feature>` used at `<site>`; use a form the kit has, or select another kit (decision GA-66 moved the five notes of the earlier template to `G90108 gate_outputs_split_banks`, `G90109 block_kit_param`, `G90110 part_not_in_kit`, `G90111 clock_source_unknown` and `G90112 pll_ref_set_unsupported`) | error, not waivable | galena stage 9 (target kit) | 6.7 | A84 |
| `G90102 clock_region` | regional clock `<c>` reaches `<load>` outside region `<r>`; fix site cuprite pin `<pin>` | error, not waivable | galena stage 9 (clock regions) | 6.7 | A85 |
| `G90103 raw_constraint` | hand-written constraint `<file or directive>` in the source set | error, not waivable | galena stage 9 (constraints) | 6.7 | A86 |
| `G90104 powerup_init_unsupported` | initial value at `<site>` cannot be loaded at power-up on kit `<kit>` (`powerup_init: <value>`) | error, not waivable | galena stage 9 (target kit) | 6.7, 6.15 | A87 |
| `G90105 constraint_unsupported` | kit `<kit>` cannot express `<constraint>` for `<site>`, or emitted line `<line>` matches no netlist port | error, not waivable | galena stage 9 (constraints) | 6.7, 6.15 | A88 |
| `G90106 ip_version_unpinned` | import `<pkg>` is not pinned | error, not waivable | galena stage 9 (versions) | 6.10 | A89 |
| `G90107 freq_band_unknown` | domain `<d>`: frequency band not derivable from `fabric` and the band of the clock source's owner (an owner that writes no `ppm` gives none, decision N14-L679); a board clock net needs a frequency band, or the set of bands its `setting` admits, in `board_netlist` (a cuprite fix) | error, not waivable | galena stage 9 (target kit, domain frequency) | 6.7 | A14 |
| `G90108 gate_outputs_split_banks` | the two gate outputs of the bridge `<bridge>` are bound in different IO banks or with different `io_standard` or `drive`, so the kit constant `t_co_skew_max` does not hold; bind both in one IO bank with one `io_standard` and `drive` (a cuprite pin change; formerly note `t_co_skew`) | error, not waivable | galena stage 9 (target kit) | 6.10, 6.7 | GA-66 |
| `G90109 block_kit_param` | `f_pwm:` and `align:` are block-kit forms and `<module>` is built against a board; write `mode: <power mode>` (formerly note `block_param`) | error, not waivable | galena stage 9 (target kit) | 6.15 | GA-66 |
| `G90110 part_not_in_kit` | the board's FPGA part `<part>` is not in kit `<kit>`'s `parts` list; select the kit of that part's family (decision GA-37; formerly note `part_family`) | error, not waivable | galena stage 9 (target kit) | 6.7 | A84b |
| `G90111 clock_source_unknown` | `from: kit.<name>` names no entry of kit `<kit>`'s `clock_sources`; name one of its entries (formerly note `clock_source`) | error, not waivable | galena stage 9 (target kit) | 6.7 | GA-66 |
| `G90112 pll_ref_set_unsupported` | a `pll:` on a board clock whose band is a set of more than one band, or on a kit source with `pll_ref: false`; drop `pll:` or state the one band (decision GA-41; formerly note `pll_ref_set`) | error, not waivable | galena stage 9 (target kit) | 6.7 | GA-66 |

## Kernel-registry codes galena emits

An `R` or `T` code here keeps its case in the code's letter directory (lithos 11.11, directory rule 2), not in `conformance/galena/`.

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `T50405 fidelity_requirement_unmet` | test `<t>` requires `at fidelity covers [<k>]`; run `<r>` omits `<k>` | error, not waivable | galena fidelity derivation (CANON K34) | 6.9 | A23 |
| `T50406 within_across_resampler` | `within(<eps>) across resampler <r>; compare at one rate` | error, not waivable | galena relation check | 6.4 | A24 |
| `T50805 lowering_field_missing` | `LoweringManifest@1` of run `<r>` lacks `<field>` | error, not waivable | galena run manifest | 6.9 | A26 |
| `R26320 relation_direction` | `<module>` `side <s>` does not match relation `<rel>` | error, not waivable | relation check (CANON K34) | 6.4 | A27 |
| `R26324 eps_unaccounted` | eps `<e>` has no `unmodelled` term | error, not waivable | relation check | 6.4 | A28 |
| `R26327 widening_unretirable` | term `<t>` has a `retire:` CANON K2, K10 or K34 refuses | error, not waivable | term retire check (CANON K9, K10) | 6.4 (plant solvers) | A29 |
| `R26328 widening_zero` | term `<t>` has an authored or underivable zero-width band | error, not waivable | term band check (CANON K9) | 6.4 (plant solvers) | A30 |
| `R26329 structure_change_in_fit_chain` | `#fit` chain of `<plant>` changes its mode set at fit `<n>`; a new mode set is a new subject | error, not waivable | fit chain check (CANON K1, K7) | 6.4 (plant solvers) | A31 |
| `R26332 fit_unpinned` | read of `<plant>` has no `#fit=<n>` | error, not waivable | carry read check (CANON K7) | 6.4 (plant solvers), 6.11.2 | A32 |

## Kernel and family codes galena meets (emitted by the kernel ledger join, the test runner or an engine adapter)

| Code | Template | Severity | Layer | Section | Card |
|---|---|---|---|---|---|
| `C53722 dead_time_unproved` | K6b `dead_time` row `<id>` has no `proved` or `refuted(..)` proof (`<what>`) | error, not waivable | kernel ledger join (cuprite-owned code, CANON K3, K6b) | 6.11.1.3 | A19 |
| `C53724 settle_window_unproved` | K2 `duty_max` row `<id>` has no `proved` or `refuted(..)` proof (`<what>`) | error, not waivable | kernel ledger join (cuprite-owned code, CANON K2, K3) | 6.11.1.2 | A20 |
| `C53808 panic_path_unproved` | CU-B2 row `<n>` has no `proved` or `refuted(..)` proof (`<what>`, e.g. `no_watchdog_line`) | error, not waivable | kernel ledger join (cuprite-owned code, CANON K37) | 6.11.1.2 | A18 |
| `R26205 carry_cycle` | carry cycle `<a> -> .. -> <a>` among v carries | error, not waivable | kernel carry graph (CANON K36) | 6.10 | A33 |
| `R26337 computed_from_missing` | v carry `<id>` written without a `computed_from` field | error, not waivable | kernel carry envelope (CANON K36) | lithos 4.11 | A34 |
| `R26310 proof_stale` | proof `<id>` was computed against an input its prover did not record (`<x>`); a tool defect | error, not waivable | kernel staleness (CANON K32) | lithos 4.11 | - (A35 withdrawn: kernel `defect` case) |
| `R26204 proof_hand_written` | proof file `<file>` is in the tree; proofs are written only by `lithos check`, to the run cache | error, not waivable | kernel re-derivation (CANON K33) | lithos 4.6 | A36 |
| `R26336 premise_reason_unchecked` | `retire: premise(<reason>)` on term `<t>`: the reason is outside `destructive`, `one_shot`, `unsafe_to_excite`, `unobservable`, or its kernel check fails (CANON K10) | error, not waivable | kernel premise check (CANON K10) | lithos 4.6 | A37 |
| `R26301 export_unproved` | exported obligation `<id>` (not an `Obligation@1` row) has no proof from `<prover>` | not waivable; a report in plain `check` and an error under `--release` when the proof is `unproved: missing_evidence` or `no_prover` (lithos 4.6, 6.10), else an error | kernel ledger join | 6.10 | A90 |
| `R26306 unspecified_at_release` | impl-only unit `<u>` named by policy grades `unspecified` | error, not waivable | kernel release check | 6.4 | A91 |
| `T10103 duration_missing` | test `<t>` has no run length | error, not waivable | test runner | 6.9 | A92 |
| `T20103 wave_args_unbound` | bare wave `<w>` in `drive`; apply its transaction arguments | error, not waivable | test runner (waves) | 6.5 | A93 |
| `R10320 wave_lanes_ragged` | wave `<w>` lanes have unequal lengths | error, not waivable | parse (waves) | 6.5 | A94 |
| `R10208 unit_type_parens` | `()` in a type or value position; write `void` (a type) or leave the list out | error, not waivable | parse | 6.2 | lithos 13.11 |
| `R10209 elab_list_empty` | an empty elaboration list `#()`; leave `#( )` out | error, not waivable | parse | 6.3 | lithos 13.11 |
| `P00101 producer_input_unsupported` | engine `<e>` refuses `<construct>` (e.g. several clocks) | error, not waivable | engine adapter (formal producers) | 6.9, 6.14 | A95 |
| `P00206 adapter_tool_unlisted` | `attested` carry from tool `<t>` not in `policy { admit_attested }` | error, not waivable | external evidence adapter (v0.5, lithos 4.7) | 6.9, 6.15 | A96 |
| `R10201 syntax_unexpected` | a token the registered grammar does not allow | error, not waivable | parse | 6.4, 6.7 | lithos |
| `R25301 kind_mismatch` | same dimension, different kind, or unequal dimensions | error, not waivable | regolith kinds | 6.4 | lithos |
| `R26341 ledger_not_released` | release build whose `ledger@release` record is absent, refused or stale | error, not waivable | kernel release check | 6.9 | lithos |
| `M00120 engine_missing` | the lock lacks a line of pinned engine `<id>` | error, not waivable | engine lock | 6.4, 6.9 | lithos |
| `M00122 program_missing` | engine `<id>` is not installed at its pinned version and hash | error, not waivable | engine lock | 6.4, 6.9 | lithos |

## Safe-off findings: `G70301 safe_off_unproved` and the codes split from it

Decision GA-62 listed nine causes of one code. Under decision GA-66 (owner ruling O1; CANON K30 rule 7, one fix rule per code) seven of them are codes of their own, because each has its own fix-it over different facts, and the two outcomes of the off-proof stay one code: `G70301 safe_off_unproved` is printed when the off-proof is not `proved`, with the outcome word `off_check_refuted` or `off_check_unproved` as the witness field `cause` (CANON K30 rule 8: the reason word of an off-proof that is not `proved`; the fix reads from the printed witness or reason). Each finding is printed once per module and code. Each row restates a rule of 6.9, 6.10 or 6.11 and adds none.

| Code | Former cause | When | Primary span | Fix-it |
|---|---|---|---|---|
| `G70301 safe_off_unproved` | `off_check_refuted` | the off-proof `outputs == off_level while (kill or not enable or in reset)` is `refuted(<witness>)` (6.10) | the `std.half_bridge` instance | remove the logic between the bridge output and the pin that the witness names |
| `G70301 safe_off_unproved` | `off_check_unproved` | the off-proof is `unproved: <reason>` (any reason of lithos 2.4.3, `bound_k` included; 6.10); witness field `reason` | the `std.half_bridge` instance | by reason, as the `unproved` outcome prints it; for `bound_k` write the depth with `within (<n>cycles at <d>)`. The off-proof is the row `galena:<module>.<inst>.off_check`. |
| `G70304 off_level_literal` | `off_level_literal` | `std.half_bridge#(off_level: <literal>)` differs from the `off:` level of the gate net its outputs bind (6.10, 6.11.1.3) | the `off_level:` argument | write the net's level; it is a binding, not a choice |
| `G70305 idle_level_literal` | `idle_level_literal` | `std.heartbeat_watchdog#(idle_level: <literal>)` differs from the pull of the beat net (6.11.1.4) | the `idle_level:` argument | write the net's pulled level |
| `G70306 enable_field_missing` | `enable_field_missing` | a bridge whose PWM is RTL, in a module whose regmap has no `enable: Enable` field (6.8, 6.11.1.4) | the `enable:` argument of the module's first `std.half_bridge` | add `enable: Enable rw = .disabled commit at <carrier event> reset_on <wd>.trip;` and bind `enable: regs.enable == .enabled` |
| `G70307 enable_not_reset_on_trip` | `enable_not_reset_on_trip` | the `enable` field does not name its watchdog's `trip` in `reset_on` (6.8, 6.11.1.4) | the `enable` field | add `reset_on <wd>.trip` |
| `G70308 kill_not_trip` | `kill_not_trip` | a `std.half_bridge` of the module takes `kill:` from anything other than its watchdog's `trip` (6.9, `panic_path`; 6.11.3 step 6) | the `kill:` argument | bind `kill: <wd>.trip` |
| `G70309 heartbeat_ports` | `heartbeat_ports` | the module declares two or more ports with `role: .heartbeat` (6.10) | the second such port | keep one heartbeat port per bridge module |
| `G70310 beat_source` | `beat_source` | the module's `std.heartbeat_watchdog` takes `beat:` from a signal other than its heartbeat port (6.10) | the `beat:` argument | bind `beat:` to the port marked `{ role: .heartbeat }` |
| `G70311 duty_cone_leaf_unchecked` | (new, decision GA-67) | a release build in which an `inst` in the duty cone of a `std.half_bridge` is a leaf wrapped without a model (6.4, 6.11.1.5) | the `inst` | give the module a `model`, so the cone walk enters it |

## Codes galena does not emit

Cuprite publishes and checks the board rows galena proves or reads; these are cuprite's own codes and are not galena diagnostics: `C53810 heartbeat_row_missing`, `C53811 heartbeat_net_unbound`, `C53812 mixed_commit_owner_unsupported`, `C53725 settle_window_no_trigger`, `C51101 bank_rule` (6.2). Quartzite's coherence code for a split group write over the bus is `Q33601 commit_group_split` (quartzite); the galena-side group rule is `G30303 commit_group_split_domains`.

## Std form lowerings

The std forms (the `rose`/`fell` methods, `debounce(20ms)`, `shared`, the FIFO arrow, the `.sat` narrowing at every width) lower as printed in the build report; none is a second spelling of another form, so none is sugar in the sense of lithos 3.1 principle 11, and galena has no sugar form (the `let` call of a single-output crossing primitive is a core form, 6.3; lithos 3.7, decision N14-L72); the lowerings are normative and versioned with the target kit and the galena version. Operator and method rules are in 6.2.
