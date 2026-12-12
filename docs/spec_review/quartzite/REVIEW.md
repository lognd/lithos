# Spec review: quartzite (ticket ~ACPN3EY)
Status: current

Reviewer: automated review, 2026-12-12. Scope: docs/spec/quartzite/ (190 files, 1.66 MB), vertical
slice first (lithos 14.5). Rule: scenario or it is not a finding; prefer deletion. The spec was not
edited. Items in docs/notes/KNOWN_GAPS_r51.md are not repeated.

Counts: S0 = 0, S1 = 5, S2 = 7. Coverage is partial: 22 of 190 files read in full (list at the
end). No gate script was run (none delivered). No tool exists to run a card; every card verdict
below is a hand reading.

## S1

### S1-1 The slice dead time is 111.8 ns by the pick rule, 100.0 ns by the slice text

Files: quartzite `01_core_language/s05_logic_levels_polarity_pins_and_ports.md` 5.1a rule 1;
lithos `14_implementation_plan/14_5_first_vertical_slice.md` 14.5.5 and out_1 / out_2; quartzite
`cards/CARDS.md` C53701 witness.

Scenario. `dead_time: 100ns..=120ns` on `tim1` at a 170 MHz timer clock (tick 5.882 ns).
Representable values inside the interval: 17 ticks = 100.00 ns, 18 = 105.88, 19 = 111.76,
20 = 117.65. Rule 1: "picks the one nearest the interval's midpoint, ties to the larger". The
midpoint is 110 ns, so the pick is 19 ticks = 111.76 ns (distance 1.76; 18 ticks is 4.12 away).
lithos 14.8 IR-15 confirms the pick rule is part of the take semantics.
14.5.5 says "the solved dead time is 17 ticks = 100.0 ns exactly" and every slice number uses 0.1 us:
- out_2 and card C53701 witness `window = "1.15us"` (1.25 - 0.1). With 111.76 ns: 1.138 us.
- `duty_max_allowed` 0.906 / 0.951 (14.5.1, 14.5.5, CANON K14). With 111.76 ns: 0.9051 / 0.9503.
An implementation that follows rule 1 fails out_2 and the C53701 case on the witness string.

Edit (mechanical, no rule changes; only 17 ticks lies in 95..105 ns: 16 = 94.12, 18 = 105.88):
- old: `dead_time: 100ns..=120ns`
- new: `dead_time: 95ns..=105ns`
- every occurrence: quartzite s05 (3), app_a (1), app_g (4), CARDS (7, the Q43015 and Q43017
  fix lines included); lithos 14.5.4 (4); cuprite cards and 7.19 where the same string appears
  (not counted by me; the cuprite reviewer owns them).
Rejected: changing rule 1 to "smallest" (breaks B5.5's `450ns..=550ns` -> 500 ns); changing 14.5.5
to 111.8 ns (moves CANON K14 numbers in four products).

### S1-2 `back_calc(0.5)` is a bare number in a 1/s slot

Files: quartzite `08_appendices/app_g_worked_examples.md` G.1 (prelude), lines 156-157; lithos
14.5.4 `firmware/prelude.qz` (verbatim copy); CARDS prelude (`back_calc(2.0)`), CARDS Q26503 fix,
s34 `07_34_6_cards/00_34_6_cards.md` line 41.

Scenario. lithos 4.12: `aw: clamp | back_calc(kb)`, "kb in 1/s", and law step 7 multiplies
`kb * ts * (u_applied - u_raw)`, so `kb` is a quantity. Quartzite 7.1: "A bare number where a
quantity is expected is `R25201 dimensionless_literal`". The same constructor writes every other
gain with its unit (`kp: 0.8[V/A]`). So the slice prelude is refused with `R25201
dimensionless_literal` and out_1 ("No refusal code prints", exit 0) cannot be produced. The other
reading (kb dimensionless) makes step 7 add `V*s` to `V`.

Edit (keeps 4.12 and the card's "Correct C", which multiplies by `dt`):
- G.1 prelude and lithos 14.5.4, twice each: old `aw: back_calc(0.5)` -> new `aw: back_calc(0.5Hz)`
- CARDS line 9, CARDS line 1032, s34.6 cards line 41: old `back_calc(2.0)` -> new `back_calc(2Hz)`
Not verified: that `Hz` is the accepted spelling of a bare 1/s rate (7.1 calls `Hz` a dimension
with `baud` as a kind of it; no text shows a 1/s gain literal). If it is not, 4.12 needs the
spelling stated in its `aw:` comment.

### S1-3 The `pwm` card prelude and card C53706 declare ADC sensors with no `bandwidth`

File: `cards/CARDS.md` line 10 (Prelude `pwm`) and the C53706 card.

Scenario. Prelude `pwm` adds `sensor ia: adc adc1.ch(1) from board.i_a;` and the same for `ib`.
12.2 Aliasing: "A sensor with neither is `Q07202 decision_adc_bandwidth_missing`", and of a
chain-bound, carrier-synchronous sensor: "It still writes `bandwidth f`"; the margin "stays a
program value" and std carries none (`Q07215 decision_adc_alias_margin_missing`); the prelude
`policy` line sets neither. So the accept run of every `# prelude: pwm` case (Q26502, Q26501,
T20202, Q33601, C53701) emits `Q07202 decision_adc_bandwidth_missing` (and `Q07215
decision_adc_alias_margin_missing`) with `allow = []`, and fails by the runner rule. C53706's
accept source (`sensor vbus: adc board.adc2.ch(3) from board.v_bus;`) fails the same way.

Edit:
- CARDS line 10: old ``sensor ia: adc adc1.ch(1) from board.i_a;`, `sensor ib: adc adc1.ch(2) from board.i_b;``
  new ``sensor ia: adc adc1.ch(1) from board.i_a bandwidth 2kHz alias_margin 20dB;`, `sensor ib: adc adc1.ch(2) from board.i_b bandwidth 2kHz alias_margin 20dB;`` (the G.1 lines)
- C53706 refuse: old `from board.v_bus range 0V..=60V;` -> new `from board.v_bus range 0V..=60V bandwidth 5kHz alias_margin 20dB;` (`range` stays at column 52, so `at` is unchanged).

### S1-4 Cards call functions and name types the prelude list does not declare

File: `cards/CARDS.md` line 9 (the prelude list) against the fences.

Scenario. The prelude is "generated ... from this list": the five fixed lines, the `runtime` block,
the root, the consts `cfg_d`, `kp`, `ki_ts`, `id_ref`, `theta`, and the input ports. The fences
call `svm(..)` (Q26502, Q26501, Q33601, C53701), `slerp(..)` (Q25508), `use_alt(..)` (Q44802),
`refine(..)` (Q34245) and name `Stamped<m>` (Q44802) and `Quat<f32>` (Q25508, Q25510). None is in
the list, and none is in the std names table of 2.4. `svm` cannot be taken from G.1: there it is
`fn svm(v: AlphaBeta<V<..>>) -> Duty3`, while the cards pass a scalar `V` and index the result
(`s[0]`). A corpus built from the text has unresolved names in both runs of 8 cases.

Edit, CARDS line 9:
- old: `the consts `cfg_d` (a `PidCfg`, 34.0, with `aw: back_calc(2.0)` and `limits: -12V..=12V`), `kp`, `ki_ts`, `id_ref`, `theta`;`
- new: the same text, then ` the helper signatures a fence calls and does not define, bodiless as in G.1 (prelude): `fn svm(v: V<fixed<i16, 11>>) -> Duty3;`, `fn slerp(a: Quat<f32>, b: Quat<f32>, t: f32) -> Quat<f32>;`, `fn use_alt(alt: m<f32>);`, `fn refine(e: A<f32>) -> A<f32>;`, and `layout Stamped<T> { value: T, t: Instant<tick> }`;`
The parameter types are my reading of the call sites, not spec text; the owner should fix them.
`Quat` needs a defining section or a row in 2.4 (I did not find one in the files read; s14 unread).

### S1-5 Card C53807 writes a root with no leaf, which CARDS itself says is refused

File: `cards/CARDS.md` C53807 (line 1136) against line 9.

Scenario. Line 9 drops the prelude root when `main.qz` has no task and no handler leaf because
"the root would have no leaf, `Q37223 mode_without_live_leaf` on the implicit mode". The C53807
refuse source has no task and writes `supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s
window 50% { }`. By the card file's own rule both runs emit `Q37223 mode_without_live_leaf`; the
accept run has `allow = []` and fails. The source also has no context, so `proved_by
quartzite:case.<unit>` has no unit to name (G.1: row 1 is "proved by task current's prologue").

Edit, C53807 refuse fence (line 1 is unchanged, so `at = 1:71` holds):
- old line 3: `supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { }`
- new lines 3-5: `task current() { ph_a.duty(0%) commit at tim1.update; }` / `run current() every 50us deadline 40us budget 18us;` / `supervise root: Watchdog(board.iwdg) every 250ms startup 1.5s window 50% { leaf current; }`
Depends on S2-3 (a task body naming a top-level handle).

## S2 (brief)

1. 2.1 says "`with` and `within` are reserved too"; 2.4 says only the 18 words of lithos 3.2 are
   reserved, and `with` is not one of them (`let with = 1;`: refused by 2.1, legal by 2.4).
   Delete "`with` and `within` are reserved too, " from 2.1.
2. T20202 card: "layer: quartzite stage 2 (THIR)"; 29.1 lists "commit coherence (`commit at`)" at
   stage 3. One of the two is wrong; the stanza `stage = 2` follows the code digit either way.
3. Cards T20202, Q33601 and F50607 use a top-level take handle (`ph_a`, `pwm`, `pumps`) inside a
   task body without passing it on the run line; G.1 passes every handle as a parameter. 19.1 says
   board values are linear and "stored at top level"; I did not find the rule that lets a task
   body name one (20.1 body file unread). If none exists these accept runs fail.
4. Q25508 accept: `slerp(q_ref, a, 0.1)`. By 2.3 a literal stored into an `f32` parameter must be
   exact, so `0.1` is `Q25008 literal_inexact_float_store` with `allow = []`. Use `0.125`.
5. C53702 refuse: `vbus_f = vbus_f + 0.02 * (v - vbus_f)` mixes a `V<f32>` state with a
   `+/- auto` fixed-point reading and an inexact literal. No text says a stage-5 proving step runs
   after stage-2 diagnostics, so the case may never reach `C53702 regen_latency`.
6. Q44302 card: the refuse line writes `source("authored")`, the fix writes `source "rounding
   analysis, .."` without parentheses. G.1 uses the parenthesized form.
7. G.1 `kp: 0.8[V/A]` in a `PidCfg<A<fixed<i16, 11>>, V<fixed<i16, 11>>>`: lithos 4.12 types `kp`
   as `U/Q` and states no representation. If it is the fixed type, 0.8 is `R25009
   fixed_precision_lost`; if gains are exact const rationals, say so in 34.0.

## Checked and found consistent

- G.1 response-time rows, recomputed from the stated profile values and the cover formula of
  s01 1.2 (`N * (hi - lo + 2q) + lo + q`): tick C 1.237 / R 1.487; `adc1.eos` C 1.073 / R 2.560;
  `regen` C 5.284 / R 7.844 / R + J 9.331; `current` C 20.404 / R 34.769 / R + J 37.329; U 0.756.
  The `k` = 2 figure 60.5 us is reproduced only with N = 19 for `current` (N not derived by me).
- `at` line and column of 20 card stanzas (every Part A card and Q34815, C53706, Q88004, Q26503,
  Q25510, C53807, C53703): all correct against the fences.
- 2.4 counts: 18 reserved words, 70 fixed-job words (32 + 17 + 5 + 7 + 5 + 4).
- G.1 against lithos 14.5.4: the only differences are the three IP-6 / IP-7 changes the slice names.
- Free-running age 2 x 0.8 - 0.5 = 1.1 us; latency sum 122.9 us; carrier 170 MHz / (2 x 4250) = 20 kHz.

## Files read

In full (22): 00 none; s01 `00_intro`, `01_line_rule_outcome`, `02_rta_..`; s02 `01_2_0`, `02_2_1`,
`03_2_2`, `04_2_3`, `05_2_4`; s05; s09; s12 `02_12_2_adc`; s16 `02_16_2`; s19 `00_19`; s29 `00_29`;
s34 `01_34_0`; app_g; cards/CARDS.md. Outside quartzite: lithos 14.5 (lines 1-428), lithos 4.12
(lines 1-50). Grep only: s07, s20 intro, s28, s32 stage 0 and stage 2, lithos 3.6, 14.8, CANON.

Not read (168 files), among them slice-relevant ones: s03, s04, s06, s07, s08, s10, s11, s13, s14,
all of s12 except 12.2, s15, s16 16.1 / 16.3 / 16.4 / 16.5, s17, s18, s19 cards, all of s20 (20.0,
20.1, 20.2, 20.3, 20.4), all of s21 (21.1, 21.3, 21.4), s22, s23, s24, s25, s26, s27, s28, s30,
s31, s33, all of s32, s35 to s41, appendices A to F, 00_front. The cover counts `N` of 20.4, the
21.3 recurrence, the 12.7 latency rule and the 23.5 panic path were therefore not checked against
their defining text.
