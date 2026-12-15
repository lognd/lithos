# Ticket ~F8NM0X9: galena audit (newcomer and veteran passes) and proposed decision rows

Status: current

Scope: [galena chapter 6](../../spec/galena/README.md), the 6.13 code table, 6.3, 6.7, 6.10, 6.11 and the case tree
`conformance/galena/`. Read as written; nothing was run (no galena compiler exists). No normative text was edited:
the rows below are proposals, numbered `PG-n`; the dispatcher assigns the next free `N14-*` ids when one is applied
(handoff rule 3: scenario, minimal edit, decision row, gates). Cases added by this ticket are listed in
[conformance/galena/DEFECTS.md](../../../conformance/galena/DEFECTS.md).

Coverage state: every active `G` code has a case directory (`conformance_lint` reports no missing). The weakness is
depth, not breadth: codes whose template or section names several causes have one case, and 34 cases depend on cuprite
fixtures that are named but not given (DEFECTS.md).

## Findings

| Id | Sev | Pass | Finding | Scenario |
|---|---|---|---|---|
| F-G01 | S1 | veteran | `G40301 comb_cycle` and `G40302 comb_path_unassigned` both claim a self-referencing `out` port. 6.3 says an `out` port is driven "as a `wire`" (read before assignment is `G40302`) and also lists `out` port among the nodes whose self-dependence is `G40301`. | `module t(led: out bool) on sys { led = not led; }` : two codes apply, the spec picks neither. The `wire x; x = not x;` example is `G40302`, the `let a = not b; let b = a;` example is `G40301`; the `out` port case is between them. |
| F-G02 | S2 | newcomer | `let` is order-free (a name is visible in the whole body) but `wire` reads are order-sensitive. The same word "combinational" covers both; nothing in the `G40302` template says which reading applies. | A newcomer who writes `let b = a; let a = x;` is accepted; the same two as `wire` with assignments is `G40302`. |
| F-G03 | S2 | veteran | `G40302` template names no primary span for the "never assigned" path case. The existing case points at the read of `x`; an `out` port that is assigned under an `if` with no `else` has no read. | `if go { led = a; }` : span could be the port, the `if`, or the module header. Case `G40302_comb_path_unassigned__if_without_else` picks the port declaration (1:29). |
| F-G04 | S2 | veteran | `G22104` and `G30301` are in no CODES row and in no vacancy row (`G60403` is vacant by R1-D21; `C53105`, `C53902` likewise). CANON K30 says a vacated number is never reused. | A later author may allocate `G22104` or `G30301` for an unrelated rule; K30 cannot tell they were once used. |
| F-G05 | S1 | veteran | `G70301 safe_off_unproved` has template `<cause>` with no closed list; 6.10 and 6.11.1.2-4 name at least eight causes in prose (literal `off_level` differing from the net's `off:`; the off check refuted; the off check unproved for a reason other than `bound_k`; no `enable` field; `enable` not `reset_on <wd>.trip`; two or more heartbeat ports; a counter on a signal other than the heartbeat port; literal `idle_level` differing from the net's pull). One case (A12) exercises one. `message_contains` for the others can only be the tokens of the source line. | A compiler that emits `G70301` for the A12 cause and for nothing else passes the corpus. |
| F-G06 | S2 | veteran | `G30102 reset_domain_crossing` has two unrelated triggers in one template (a reset applied in another domain; a domain with `n != 1` `reset:` entries `sync: <d>`). One case. | A fabric with two `reset:` entries syncing `sys` is refused by the second trigger only; no case says so. |
| F-G07 | S1 | veteran | `G90101 target_cannot_honor` carries five notes (`t_co_skew`, `block_param`, `part_family`, `clock_source`, `pll_ref_set`); only `part_family` has a case. The notes are the observable difference between five rules. | `from: kit.nosuch` (`clock_source`) and a `pll:` on a multi-band board clock (`pll_ref_set`) have no case. They need the kit fixture. |
| F-G08 | S2 | newcomer | 6.7 says each crossing primitive requires `stages:` or `mtbf:` with no default. No code is named for omitting both, and none for `mtbf:` that derives fewer than 2 stages. | `ff_sync#(dst: sys)(a, init: false, reset: dst)` : probably `G20502 elab_arg_missing`, not stated. |
| F-G09 | S2 | veteran | 6.3 and 6.11.1.5 state that a module wrapped without a model is a leaf checked by neither `G70302` nor `G70303` (already in KNOWN_GAPS_r51); the build report does not list the unchecked leaf. A silent gap in the safe-off story. | A bridge instantiated through `impl vendor` with no model passes all three G7030x codes. |
| F-G10 | S2 | veteran | `G30111 shared_second_writer` case is a fragment (`a`, `b`, `c`, `d` undeclared). The template's two sites (`<site>` first and second) are not both in the `at` list; only the second is. | The case cannot parse as a module even under the fabric fixture. Already in DEFECTS.md; unchanged. |
| F-G11 | S2 | newcomer | The `__qualifier` rule (11.11) says a qualifier names a product or a cause; a cause qualifier is not listed in CODES.md, so a reader of the code table cannot find it. | `lithos explain G70301` is generated from the case tree (11.11), but no cause list exists to generate it from (F-G05). |

## Proposed decision rows

| Row | Proposal | Rationale | Amends |
|---|---|---|---|
| PG-1 | An `out` port is a node of `G40301 comb_cycle` when its value depends on itself through combinational logic. `G40302 comb_path_unassigned` applies only when the port is unassigned on some path or read before its own first assignment on a path that assigns it later. `led = not led;` is `G40301`; `wire x; x = not x;` stays `G40302` (the `wire` is read before any assignment). | Removes the double claim (F-G01) with the smallest edit: one sentence in 6.3 (`p = expr;` row) and one case. | 6.3 `let, wire` and `p = expr;` rows |
| PG-2 | The `G40302` primary span is the first read of the unassigned name; when there is no read, the declaration of the `wire` or `out` port. | A deterministic span for the corpus (F-G03). The case `G40302_comb_path_unassigned__if_without_else` already uses it. | 6.13 template note |
| PG-3 | Record `G22104` and `G30301` as vacant in CODES.md (as `G60403`) and in R1-D21. | K30: a vacated number is never reused (F-G04). | R1-D21, CODES vacancy rows |
| PG-4 | `G70301` carries a closed `cause` witness key with the values `off_level_literal`, `off_check_refuted`, `off_check_unproved`, `enable_field_missing`, `enable_not_reset_on_trip`, `heartbeat_ports`, `watchdog_counter_signal`, `idle_level_literal`. A conformance case per value, `G70301_safe_off_unproved__<value>`. The rendered message begins `<cause>:`. | Makes F-G05 testable and makes `lithos explain` generable. Eight values are the 6.10 prose causes; no new rule. | 6.10 Safe-off level, 6.13 template |
| PG-5 | `G30102` and `G90101` keep one code each; each trigger and each note gets a qualified case (`__duplicate_reset_entry`, `__clock_source`, `__pll_ref_set`, `__t_co_skew`, `__block_param`). | F-G06, F-G07: coverage by cause, no new codes. | 11.11 coverage clause |
| PG-6 | Omitting both `stages:` and `mtbf:` on a crossing primitive is `G20502 elab_arg_missing`; `mtbf:` that derives fewer than 2 stages gives the floor 2 and is not an error (the stage count is printed in the Crossings section). | F-G08: names the existing code instead of adding one; keeps `G30201 sync_stages_unsafe` for an authored `stages:` below 2. | 6.7 table row text |
| PG-7 | The build report lists every module wrapped by `impl vendor` without a model as `unchecked: no_model` under Safe off. | F-G09: the gap is printed, no new check. | 6.9 Report sections |

## Newcomer notes (no change proposed)

- The three spellings `state x: T = v noreset;`, `wrapping`, `+%=` appear in 6.3 in one table cell; a first reader needs the GLOSSARY entry for store mode before the row parses. Fine as a reference, hard as a first read (6.0 does not use them).
- `at async(btn)` names a pin as the clock source of a port; the corpus uses it as `a: bool at async(btn)` where `btn` is not a declared name. 6.3 states the form but not that the argument names the port itself or a board pin.
