# Ticket ~AE2096H: cuprite corpus, 0.1 rules and N14-C77..C93 -- undetermined points

Status: current

Scope: `conformance/cuprite/` only. Expected outputs were read from the spec (7.3, 7.3a, 7.3b, 7.5, 7.18,
7.21, DECISIONS N14-C77..C93); no toolchain ran a case. Validation: `tools/conformance_lint.py`
(SUMMARY {}) and `tools/grammar/check_grammar.py --corpus conformance/cuprite` (382/382).
Linked from [conformance/cuprite/DEFECTS.md](../../../conformance/cuprite/DEFECTS.md).

## Cases written

| Case | Rule | Status |
|---|---|---|
| `C52201_af_illegal__pull_on_output` | N14-C81 `pull(..)` on a `gpio.out` row | new, full |
| `C50801_logic_level__series_fet` | N14-C80 far high level from the far pull's rail | new, full |
| `C50101_unconnected_pin__exposed_pad_net` | N14-C89 `exposed_pad` `joins` (fixture `fx_ep` added) | new, full |
| `C53111_series_pin_placed_twice` | 7.21 v0.5 net authoring (1) | stub -> full, tier 0.5 by `lithos.toml` |
| `C53112_series_part_not_two_terminal` | 7.21 v0.5 net authoring (1), note `polar` | stub -> full, tier 0.5 by `lithos.toml` |

## Undetermined points (proposed rows; none applied)

| # | Point | Where | Effect on the corpus | Proposed resolution |
|---|---|---|---|---|
| U1 | `unproved: <what>` is "an outcome with no code" (7.18 intro), yet N14-L21 keeps prover silence an error and a schema-1 stanza needs a `code`. No case can expect the `unproved` outcomes of N14-C86 (channel between `v_th` and the lowest `rds_on` row), N14-C88 (capacitor, diode, LED or TVS with no `v` / `v_r`), N14-C89 (pad with no `joins` off the ground net), N14-C93 (1) (no `drive` model at load), (2) (v0 parasitic readers), (3) (no `t_f`), (4) (no pull band or `i_leak`). `C53102 addr_unstrapped` is written as "an `unproved: missing_fact`" under a code, the other reading | 7.18, 7.5 E5 E8 E9 E17 E25, 11.11 | these sub-rules have no refuse case | an 11.11 stanza form for an unproved row (`[[unproved]]` with `row`, `what`), or state that an unproved row prints under the row's code at level error |
| U2 | `drive` is both the driver-type field (`drive: push_pull`) and the key of a pin's PWL model (`pins.<p>.drive`, 7.3b `pwl` paragraph); no fence shows a PWL `drive` model | 7.3, 7.3b, 7.5 E8 | no case for E8 reading the PWL model at load (N14-C93 (1) refuted branch) | give the spelling (for example `models: { drive_<p>: pwl(..) }` or `drive: push_pull(pwl(..))`) in 7.3b |
| U3 | `C50801` behind a level-shifting FET: whether `<a>` names the near driver (`u1.o`) or the FET pin on the far net (`q1.d`) | 7.18 `C50801`, N14-C80 | `__series_fet` expects `a = "u1.o"` | state it in the template |
| U4 | `C53111` span (member reference or `series` line) and the `C53112` note `polar` (in 7.21, not in the 7.18 template) | 7.18, 7.21 | `C53111` `at` is the member `r1.p2`; `C53112` `at` is `d1` in the `series` line, `polar` only in the witness | state span and note in 7.18 |
| U5 | A rail whose only members are `series` parts cannot be written: the single-`from` `rail_decl` requires a member, the empty body is a `net_decl` form only | 7.3a `rail_decl`, 7.21 (1) | the series cases add a load `ld` on `v3v3` | allow `{ }` on `rail_decl` when `series` lines place every pin (v0.5), as `net_decl` does |
| U6 | `C53114 bus_signal_redeclared`: `net_decl` takes an `ident`, so the derived net `<bus>.<signal>` cannot be declared again; the code has no spelling | 7.3a `net_decl`, 7.21 (2) | stub kept | say which `net` line collides (`net <bus>_<signal>`?) or let `net_decl` take a dotted name |
| U7 | `C53113 bus_role_unpaired`: the `bus` record's role keys (`controller`, `target`?) and whether `(<signal>: <pin>, ..)` is required when the facet `interfaces` section maps the signals; no fence | 7.21 (2), 7.3 `interfaces` | stub kept | one worked `bus` fence in 7.21 or 7.6 |
| U8 | 11.11 allows `tier` in any case (the runner writes the product version from it); `conformance_lint` flags `tier` on a full case (`stub_only_key`) | 11.11 stanza table, `tools/conformance_lint.py` | v0.5 cases pin the tier with a `lithos.toml` (`[cuprite] version = "0.5"`), as C53802 does | align the lint with 11.11 |
| U9 | `C53504 alternate_unbenched` needs a bench ledger store with a passing serial fitted with one `any_of` member; bench verbs ship in toolchain 0.2 (L5-D7) | 7.12, 1.4 | stub kept; not a 0.1 rule in practice | the store fixture form (11.11 "a ledger store (`refuse/store/`)") once the bench record schema is fixed |
| U10 | `C53603 __duplicate`, `__not_fitted`, `__reference` need `.kicad_pcb` fixtures (DEFECTS D8); slice 1 runs with `layout: none`; `__not_fitted` touches the not-fitted axis that N14-C76 puts at v1 | 7.20, N14-C76 | stubs kept | give the fixture files, and say whether `__not_fitted` is a v0 case |
| U11 | The BLDC fixture facets `drv8323rs`, `fet_40v_2m5` (only an excerpt), `stm32g4`, `drv8323rh`, `drv8323`, `fet_40v_onepoint` are named but not given (7.3b "What ships"; DEFECTS D3 to D6); 42 case sources cite them | 7.3b, 7.19, 14.5 | the BLDC cases (C52501, C52601, C53107, C537xx, C538xx, C539xx) cannot run; new cases for N14-C93 (4) E25 internal pull, (6) H4 `k_settle`, (7) H2 both sides need these facets and were not written | write the facets in 7.3b (or a fixture appendix) with the numbers 14.5.5 and 7.19 constrain |
