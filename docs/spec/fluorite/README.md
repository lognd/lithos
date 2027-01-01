# fluorite: fluids and thermal

Status: current

Up: [lithos](../lithos/00_README.md)

fluorite is the lithos language for heat and flow: demands (what a cooling or fluid system must do), flownets (closed element chains from a `Tank` datum back to itself: pipes, fittings, valves, pumps, exchangers, meters), media with pinned formulations and validity boxes, operating points per state, events and surge bounds, and lumped thermal nets (nodes and sourced edges ending at a sink). Each implementation `refines` its demand, and every number is a band with a source. fluorite proves cuprite's `part_temp` and `drive_limit` rows and hematite's `part_temp` rows (`Proof@1 thermal_intent`), reads hematite's `conductances` and `mass_props`, and exports `thermal_result`, `surge_cases`, `pressure_envelope`, `instruments` and pump `Dynamics@1` (CANON K4, K60-K70). Syntax is the family syntax of [chapter 3](../lithos/03_syntax/README.md); binding shared rules are in [CANON](../lithos/registry/CANON.md) (cited `CANON Kn`).

New to fluids and thermal? Read 1 (thesis and scope) and 2 (object model), then the worked examples in 8 in this order: 8.0 one chip on one heatsink with no imports, 8.0b the smallest liquid loop with its `lithos.toml` and a workspace pump row (these two run alone; every later example imports carries of other products), 8.2 an air-side heatsink reading a cuprite board and a hematite assembly (refuted as listed: the negative case) with 8.2b, the same file with a fan, every row proved, then 8.1 a liquid loop that also turns the BLDC motor's pump; 3-7 are reference. Family words (band, enclosure, box, corner, grade, posture, obligation, carry) are in [GLOSSARY](../GLOSSARY.md); trade words are in appendix B.

## Files

| Sections | File | Contents |
|---|---|---|
| 0-4 | [FLUORITE_SPEC.md](FLUORITE_SPEC.md) | 0 conventions; 1 thesis, scope and ownership, non-goals; 2 object model (nouns, element kinds, ports and nodes, thermal nets, the boundary record, media, cases and events, views, outcomes); 3 checks (demand rows and refinement, hydraulic, thermal, cuprite and hematite exchange, no-flow states, energy rule, events and surge, pump share, tests); 4 multi-fidelity ladder (levels, unmodelled terms and default bands, `hil_debt`, fits, proofs, sources, numeric profile) |
| 5-8 | [FLUORITE_SPEC_part2.md](FLUORITE_SPEC_part2.md) | 5 keywords and grammar (a delta over the shared grammar with a restriction table, keyword table); 6 carries and kernel integration (edge table, cycle check, subjects and ids, hashing); 7 diagnostics (the one code table); 8 worked examples (8.0 one chip, one heatsink, no imports; 8.0b the smallest liquid loop, standalone; 8.1 liquid-cooled board through a cold plate, pump `p1` bound to `cuprite:esc_a@r1.motor_a.port` and exported as `fluorite:chiller_loop.p1.dynamics`; 8.2 BLDC inverter heatsink reading `hematite:esc_sink`, refuted without a fan, and 8.2b with one; 8.3 heat with nowhere to go; 8.4 pump trip with a check valve; 8.5 parallel pumps and pump dynamics) |
| 9-13, A, B | [FLUORITE_SPEC_part3.md](FLUORITE_SPEC_part3.md) | 9 scope cut (the v0 / v0.5 / later table); 10 parity-testing plan; 11 implementation notes (crates and build order, kernel interfaces, risks); 12 decision register (`F-Dn`); 13 residual risk register; appendix A rejected alternatives; appendix B glossary |
| cards | [cards/CARDS.md](cards/CARDS.md) | rationale cards and one conformance case per fluorite code (`conformance/fluorite/<code>_<slug>/`), with the conformance std fixture |

## Tiers and codes

The cut table is section 9 of [FLUORITE_SPEC_part3.md](FLUORITE_SPEC_part3.md): v0 is single-phase liquid flownets and thermal nets (examples 8.0, 8.0b, 8.1 and 8.2b close every claim; 8.2 is the refuted negative case; their rows grade `assumed`, cause `authored`, because the coefficients are typed by the author, section 2.10); gas media, psychrometrics and `electrothermal_op` are v0.5. A construct outside the pinned tier is refused at stage 1 with `F10001 construct_outside_tier`. Fluorite stage-5 codes are `F5nnnn`; section 7 of [FLUORITE_SPEC_part2.md](FLUORITE_SPEC_part2.md) lists every code with its message, severity, layer and tier, and the codes fluorite emits for cuprite and hematite (`C53904 thermal_intent_refuted`, `H52401 part_temp_refuted`).

Next: [FLUORITE_SPEC.md](FLUORITE_SPEC.md)
