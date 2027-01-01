# hematite (mechanics): index

Status: current

Up: [lithos orientation](../lithos/00_README.md)

hematite is the lithos language for mechanical design as proof obligations: datum skeletons over exact-primitive bodies (STEP bodies wait for an MIT-compatible reader: no OCCT in the product, spec 1.3), tolerancing as first-class uncertainty, fits and stacks at temperature, the mate graph with its stack, load and heat projections, heat paths exported as conductances to fluorite, closed-form strength checks, mass, and the carries hematite exchanges with cuprite and fluorite. This folder is the complete, normative hematite specification. Shared rules are cited `CANON Kn` and live in [../lithos/registry/CANON.md](../lithos/registry/CANON.md); they are never restated here. Section ids are stable anchors.

| Sections | File | Contents |
|---|---|---|
| 0-12 | [HEMATITE_SPEC.md](HEMATITE_SPEC.md) | 0 conventions, 1 thesis and non-goals, 2 object model, 3 frames, skeleton and bodies, 4 tolerancing, 5 mate graph and projections (5.7 heat paths), 6 process bound and `made_by`, 7 check catalogue (v0), 8 inline vs producer, 9 multi-fidelity ladder, 10 views and inspection, 11 carries and kernel integration, 12 material and standards data |
| 13-15 | [HEMATITE_SPEC_part2.md](HEMATITE_SPEC_part2.md) | 13 grammar and keywords, 14 diagnostics, 15 worked examples: 15.0 first file (workspace, `lithos.toml`, the three packages); 15.0b L bracket with two through holes and one load; 15.1 fit, stacks, engagement and heat path; 15.2 lug static check; 15.3 late change on a load path; 15.4 late edit with stable identity; 15.5 enclosure `esc_box` for the cuprite BLDC board; 15.5a heatsink-wall variant `esc_sink` (the enclosure fluorite 8.2 and lithos 13.9 read); 15.6 rotor dynamics |
| 16-19, A-C | [HEMATITE_SPEC_part3.md](HEMATITE_SPEC_part3.md) | 16 cut (v0 / v0.5 / later, and what v0 does not check), 17 parity testing plan, 18 implementation notes, 19 decision register; appendices A rejected alternatives, B known limits and audit hooks, C reviewer questions |
| cards | [cards/CARDS.md](cards/CARDS.md) | rationale cards and one conformance case per hematite diagnostic code, with report cases |

New to hematite? Read 0.5 (in [HEMATITE_SPEC.md](HEMATITE_SPEC.md)), then 15.0, the first file (a block, a hole, a pin, one fit, one mass check, with its workspace and `lithos.toml`; [HEMATITE_SPEC_part2.md](HEMATITE_SPEC_part2.md)), then 15.0b (two blocks, two through holes, one load and one `static` check), then section 2; the rest is reference.

What exists today: this is a specification. No hematite compiler is installed by anything in this repository, and the fixture packages the examples name (`shop.example.materials`, `shop.example.process`) are listed in [cards/CARDS.md](cards/CARDS.md) and not yet delivered as directories. Open, owner decision: STEP import needs a B-rep reader, and the one specified (OCCT) is LGPL, against the licence rule N14-L345; section 1.3 states the question and decides nothing. Bodies written in exact primitives (3.3) do not depend on it.

First-week costs of a real project (12.2): transcribing licensed allowables and shop capability into packages, and one `verified_against` lock entry per tables package. A first trial needs neither: it runs on `.assumed` rows with counted waivers.

The tier cut is section 16 ([HEMATITE_SPEC_part3.md](HEMATITE_SPEC_part3.md)): a v0 compiler refuses a v0.5 or later construct at stage 1 with `H10001 construct_outside_tier` (case in [cards/CARDS.md](cards/CARDS.md)); every hematite code, this one included, is listed in section 14 ([HEMATITE_SPEC_part2.md](HEMATITE_SPEC_part2.md)).

Product neighbours: [cuprite](../cuprite/README.md) (writes `board_mech`, composes `dynamics`), [fluorite](../fluorite/README.md) (reads `conductances` and proves `require part_temp` rows), [lithos chapter 2](../lithos/02_boundaries/README.md) (ownership and the edge table, CANON K4).
