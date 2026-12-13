# 00_front -- start here

Up: [Quartzite specification index](../README.md) | Next: [1. A complete program](../01_core_language/s01_a_complete_program/00_intro.md)

This group is the entry to the whole quartzite specification: what the language is for, the rules every later section instantiates, how evidence is marked, how to read a section and its cards, and which implementation tier contains what. Read it before any other section.

| Sec | Title | File | What it settles |
| --- | --- | --- | --- |
| -- | Title and evidence markers | [00_title_and_evidence_markers.md](00_title_and_evidence_markers.md) | scope and edition, licence, where the appendices, conformance cards, decision register and code table are, and the evidence grades [A] [B] [C] [R] with the in-text markers that map to them |
| -- | How to read this document | [how_to_read_this_document.md](how_to_read_this_document.md) | reading order; the six-part bug-class card and its numbering; the language-or-library test; citation forms (`CANON Kn`, section numbers, decision ids, `<code> <slug>`) |
| G.0 | First programs | [01_first_programs.md](01_first_programs.md) | what exists today; blink, button, analog read and print, fade, each complete with its board; what `#![profile(bringup)]` leaves out and the release form; the Arduino-to-quartzite table; a quick reference of constructs and first codes (decision N14-M234) |
| 0.1, 0.2 | Goal and rules | [s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md](s00_goal_rules_key_ideas/00_0_goal_rules_key_ideas.md) | the four-outcome failure model (unrepresentable, compile error, typed outcome, counted waiver), the complete waiver shapes, timing as the A5 release premise, and the 21 rules |
| 0.3, 0.4, 0.5 | Key ideas, the feel, implementation tiers | [s00_goal_rules_key_ideas/01_0_3_key_ideas.md](s00_goal_rules_key_ideas/01_0_3_key_ideas.md) | the cross-cutting mechanisms (absolute vs delta, store modes, one owner, `within`, `commit at`, three-valued comparison, one engine, one release relation, one spelling, one arrow, ...), the target reader, and the tiers v0 (with its AVR subset), v0.5 and v1 |

## The goal in one paragraph

Quartzite makes concurrency, time, hardware edges and recovery checked. Polarity, units, scale, byte order, clock domain, ownership, ceilings, timing, modes and supervision are types or declarations the compiler checks, so the bug classes of hand-written C become compile errors with a registered code and a one-line fix-it, or typed run-time faults routed by each context's fault policy. What the build cannot see (the board matching its model, silicon errata, wiring, WCET, the toolchain, the clock) is not hidden: it is the list of named premises A1a-A7 of the release relation, each with a band and a level of the test ladder that retires it (0.1, 39).

## The rules, by number

1 exact or named rounding; 2 values separate from storage; 3 raw storage holds plain bits; 4 one inferred effect system; 5 one ceiling computation; 6 a number the profile knows is never typed; 7 obligations are values, waivers carry `because:`; 8 no warnings; 9 polarity, units, scale, byte order, clock domain and address space are types; 10 sequential reasoning only inside a lock; 11 a context names everything it touches; 12 hardware-wired flow is declared; 13 acceptance is a property of the binding; 14 the runtime owns nothing implicitly; 15 every context but `background` has a checked budget; 16 every agent has an entry state; 17 no opinions it was not given; 18 priority is derived; 19 grammar refuses ambiguity; 20 the watchdog kick is derived from the supervision root; 21 every bus has a recovery path. The full text is 0.2.

## Tiers at a glance

| Tier | Contents (0.5 is normative) |
| --- | --- |
| v0 | everything not listed below: the section 1 program, the BLDC field-oriented current loop with MCU-timer PWM and its fabric-PWM variant, the core language, numerics, sensors bound to cuprite chains, the supervision root and its heartbeat, PWM and ADC takes, `state` lifecycles and `std.control`, calibration and mirrored storage, the SIL and PIL rungs with b2b, replay and mutation, and `variant release within(..)`; `timing: measured` on every Cortex-M core, with a labelled cycle estimate per build (27.4); foreign objects under the 41.10a contract, graded `assumed`; single core. The v0 AVR subset is a single-dispatch-level slice of v0 for 8-bit AVR targets |
| v0.5 | the `model` form and `impl refines model`, the HIL backend `rig(..)`, static timing on Cortex-M0+/M3/M4 parts with no flash accelerator or cache in the path (31.1.3), pipelines and general lambdas, SPI parts and sensor sharing, Lie groups, the circuit model, `in sleep`, storage migration, security without binary verification, derived linearization, an owned foreign vector and `std` USB CDC (31.2.40), and the other items of 0.5 |
| v1 | the systems profile, binary-verified security, the deeper LTI certificates, kernel profiles and their C ABI `extern`, a quartzite guest library in a C image, multi-core, per-core PIL cycle models, XCP/A2L, the independent monitor contract |

## Read order and dependencies

A newcomer reads [First programs](01_first_programs.md) first. Otherwise: title and evidence markers, then how to read, then section 0 (0.1 and 0.2 first, 0.3 as the index to later sections, 0.5 for what a tier includes). Group 01 assumes rules 1-13 and 19; group 04 assumes rules 14-20; the shared kernel rules are in [../../lithos/registry/CANON.md](../../lithos/registry/CANON.md).
