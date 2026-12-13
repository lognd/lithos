# Ticket ~D2JEP74: cuprite rest audit (R1-R6, S2) and REVIEW F8 -- rows for DECISIONS and CODES

Status: current

Source findings: the cuprite rest audit (R1-R6, S2.1-S2.9; scratchpad `audits/cuprite_rest.md`, not in the repo) and
`docs/spec_review/cuprite/REVIEW.md` of ~NZBH8B4 (F8, S2.1-S2.9). Edits are in `docs/spec/cuprite/` on branch
`ticket/D2JEP74`. This file holds what is outside that scope: decision rows for `docs/spec/DECISIONS.md` and the
exact `docs/spec/CODES.md` changes. No case was run; every finding was verified by reading the text.

## Decision rows (append after N14-C35)

| id | decision | rationale | lives in |
|---|---|---|---|
| <a id="n14-c36"></a>N14-C36 | An adjustable regulator's `v_out` is not derived from its feedback divider in v0: the `regulator` section holds one `v_out` band; the author writes a facet of the part in the team's package whose `v_out` is the divider result (`source` naming the two resistors, so `authored`) and a hand `require` over the resistors; a reference-voltage field with derived `v_out` is v0.5. The 7.12 `any_of` comment no longer cites a divider rule. | 7.12 cited a divider rule that does not exist and no facet field holds a reference voltage; narrowing is the smallest change that lets MP1584 / LM2596-ADJ / AMS1117-ADJ boards be written | [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md#not-checked-in-v0), [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#typed-part-facts), [cuprite 7.12](../../spec/cuprite/7_12_netlist_demand_select.md) |
| <a id="n14-c37"></a>N14-C37 | The `regulator` facet section has the field `eta` (switching parts: a `Band` of efficiency ratio over the load and line range its `source` names); a `switching` part without it makes every input-current row `unproved: missing_fact <part>.regulator.eta`; the 7.10 input-current bound is `p_out / (regulator.eta.lo * v_in.lo)`. `dropout` is the linear field. | 7.3, 7.10 and 7.11 read eta from the facet, but the field list had none | [cuprite 7.3](../../spec/cuprite/7_3_board_model.md#typed-part-facts), [cuprite 7.10](../../spec/cuprite/7_10_inline_versus_producer.md) |
| <a id="n14-c38"></a>N14-C38 | A motor driver with internal FETs, a bridge whose half-bridges have separate driver parts, and an MCU-driven discrete bridge declare no `bridge` in v0: no derived `safe` load, CU-B2 row, `dead_time` row, E26 row or plant `bridge` element; the author writes the `safe` trailer on input and enable nets. A `bridge` over a part's own outputs and over several drivers is v0.5. | most public motor boards are of these kinds and the 7.1 bug-table claim read as covering them | [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md#not-checked-in-v0), [cuprite 7.1](../../spec/cuprite/7_1_thesis.md) |
| <a id="n14-c39"></a>N14-C39 | `layout: none source ".."` and the board-level `C53602 layout_unchecked` (no `layout:` line) are v0; the per-row `layout_check` waiver stays v0.5. Amends Q231 / Q768 (tier). | 7.20 (release states), 7.3 and 7.18 already used the line in v0 while 7.21, 7.22 and 7.20a put it in v0.5; a v0 board laid out outside KiCad had no release path but a waiver | [cuprite 7.21](../../spec/cuprite/7_21_v0_cut_and_tiers.md), [cuprite 7.14](../../spec/cuprite/7_14_pcb_intent_layout.md), [cuprite 7.20a](../../spec/cuprite/7_20a_manufacturing_handoff.md), [cuprite 7.22](../../spec/cuprite/7_22_decision_index.md) |
| <a id="n14-c40"></a>N14-C40 | A board laid out before its cuprite source is re-linked once by hand as a derivative board is (references from `refdes.tsv`, one link-by-reference netlist import), or releases `unchecked` under the counted waiver; keeping its original references needs the v1 `refdes` scheme. Statement only, no rule change. | every BoardRepo KiCad board has none of the three match links and would print `C53603 layout_netlist_mismatch` per part with no stated path | [cuprite 7.20](../../spec/cuprite/7_20_interchange.md#a-new-board-from-source-to-layout) |
| <a id="n14-c41"></a>N14-C41 | A port kind not in the `std.ports` list of lithos 3.6 (SWD, UART, SPI, CAN, USB 2.0 device, RF feed) is a project `proto` with an `electrical` layer or a `Signal<T>` port with its electrical `kind` written in the body; the 7.8 example is `Signal.out .. { kind: rf, .. }`; the 7.14 impedance and pair rows key on the port's electrical `kind`. | `Rf.out` and the `pair` / `rf` / `diff` proto kinds were used but not shipped | [cuprite 7.2](../../spec/cuprite/7_2_system_scope.md), [cuprite 7.8](../../spec/cuprite/7_8_port_bands_impedance.md), [cuprite 7.14](../../spec/cuprite/7_14_pcb_intent_layout.md) |
| <a id="n14-c42"></a>N14-C42 | A connector shell or mechanical pin that is a member of a `ground` is an ordinary pin, not a shield end; `C53303 unterminated_shield` and `C53301 shield_on_signal_ref` do not read it. | most dev boards tie a USB shell to GND with no chassis | [cuprite 7.7](../../spec/cuprite/7_7_reference_layer.md) |
| <a id="n14-c43"></a>N14-C43 | A `resistor` or `ferrite` part with one pin in each of two references is a join of those references, legal only as the `at` site of a `bond`, else `C53306 net_tie_without_bond`; a capacitor between references is no join. | an AGND-GND bead or 0 ohm link had no stated meaning and joined references silently | [cuprite 7.7](../../spec/cuprite/7_7_reference_layer.md), [cuprite 7.18](../../spec/cuprite/7_18_diagnostics.md) |
| <a id="n14-c44"></a>N14-C44 | A solder jumper or 0 ohm option link closed in the build is a `resistor`-class part (`mpn: none` for a pad-only jumper); one open in the build is no part, its footprint `lithos.unfitted_option` or `dnp`; its prefix is R. | Nucleo / nRF52 DK `SBn` links had no class | [cuprite 7.3b](../../spec/cuprite/7_3b_facet_files.md#header) |
| <a id="n14-c45"></a>N14-C45 | `supply_event from ..` is a cuprite port-body line (7.3a `port_field`), not an electrical-layer field, so lithos 3.6 does not list it. | 7.2 says the 3.6 list is complete, and 7.4 wrote the line in a port body | [cuprite 7.4](../../spec/cuprite/7_4_case_space.md#supply-events) |
| <a id="n14-c46"></a>N14-C46 | An `arbitrated_by` row whose prover has no proof carry is `unproved`, refused at release as an unproved export (`R26301 export_unproved`); a board with no firmware workspace waives E3 on the net (`C50301 driver_contention`, waivable) or does not release. | a board-only study had no stated outcome for a shared MISO or NRST net | [cuprite 7.11](../../spec/cuprite/7_11_power_budget_by_mode.md) |
| <a id="n14-c47"></a>N14-C47 | `compose` lines of a plant are optional; an omitted rotor or load side enters only as `unmodelled` terms. | a third-party ESC board has no modelled rotor or load | [cuprite 7.13](../../spec/cuprite/7_13_spice_as_producer.md#plant-composer), [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md) |
| <a id="n14-c48"></a>N14-C48 | 7.3a: a `package_path` part kind whose first segment is a `use .. as` alias resolves through it first; `facet_ref` takes an optional position count (`xt30.receptacle`); `compose` is `subject_ref ("." ident)+ ["#fit=" digits]`, the pin after the final ident. | REVIEW.md S2.2-S2.4: three examples did not parse under the printed productions | [cuprite 7.3a](../../spec/cuprite/7_3a_grammar.md) |

REVIEW.md F8 needs no new row: N14-C34 (batch 1) already decides it; this ticket adds the missing 7.18 `C50401` fix-it words.

## CODES.md changes (exact old / new)

1. `C53602 layout_unchecked` (one spelling of the `none` line, N14-C39):
   - old: `add `layout: kicad_pcb(..)` or `layout: none source(..)`, or waive`
   - new: `add `layout: kicad_pcb(..)` or `layout: none source ".."`, or waive`
2. `C53306 net_tie_without_bond` (N14-C43):
   - old: `| `C53306 net_tie_without_bond` | `net_tie` part `<part>` is the `at` site of no `bond` and no Kelvin tie.`
   - new: `| `C53306 net_tie_without_bond` | `net_tie` part `<part>`, or a `resistor` or `ferrite` part `<part>` with one pin in each of two references (decision N14-C43), is the `at` site of no `bond` and no Kelvin tie.`
3. `C50401 rail_source`: no change (the CODES text names no source list).
4. Registry (`docs/spec/lithos/registry/`), if it mirrors message text for C53602 / C53306: the same two edits. Not checked.

## Edits outside docs/spec/cuprite (not made)

- DECISIONS.md Q231 / Q768 row: old "Tier: v0.5. Narrowed by N14-C1." new "Tier: v0.5 for the per-row waiver; `layout: none` and the board-level refusal are v0 (N14-C39). Narrowed by N14-C1."
- lithos 3.6 (Protocols): optionally note that a port body may carry cuprite lines (`supply_event`) beside the electrical fields (N14-C45). Not required.
- This file should be linked from the spec_review index (none in scope here).

## Rejected or left open

| Finding | Outcome | Reason |
|---|---|---|
| audit R1 alternative (`v_fb` field, inline divider solve) | not taken | design; the narrowing (N14-C36) suffices for v0 |
| audit R5 optional rule (a layout seeds the `[refdes]` map) | open | it lets a layout become a design input to the lock, which 7.20 forbids in v0; needs the spec owner |
| audit R6 open point: shipping `Swd`, `Uart`, `Spi`, `Can`, `Usb.device` in `std.ports` for v0 | open | design of shipped protos (lithos 3.6 owner); N14-C41 gives the v0 spelling meanwhile. Note E16 already names `Spi`, `Uart`, `Can` protos as bus protos |
| audit S2.4 (reference prefixes) | no edit | harmless to proofs, covered by N14-C40 |
| audit S2.6 (`C53805 uvlo_window` "every functional mode" refutes boards declaring crank or reverse events) | open | the rule has no link between an event and the modes a board rides it through; smallest proposal: evaluate the first clause at the steady point and at events the board names in `require .. over supply_event`, leaving below-UVLO events to `C53815 brownout_drive_not_off`; changes the 7.19 l.437 expected row, so not applied |
| audit S2.9 (E15 accepts a connector or port member as a rail probe, as E16 does) | open | aligning E15 changes the 7.19 edit rows `delete tp_gnd` and `delete tp_3v3` (gnd and 3V3 sit on headers there) and the C51501 card; a header-only board takes the counted `C51501 rail_unprobed` waiver meanwhile |
| REVIEW S2.1 (STM32G474 48-pin has no PC5) | open | not checkable without the datasheet |
| REVIEW S2.5, S2.7 | already done | batch 1 (N14-C32, the `mcu.pa3 as gpio.in` card edits) |
| REVIEW S2.6 (bridge cards `power_mode` one line) | no edit | harmless to the runner (an `unproved` outcome), cards-only cosmetic |
| REVIEW S2.8 (`unmated` note of `j_enc`) | no edit | notes are not compared by the runner |
| REVIEW S2.9 (DNP footprints) | no edit | a DNP footprint matching no part is an `unfitted option` (7.20); tier stated |
