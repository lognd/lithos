# Appendix B. Cards without mined or incident evidence

Status: current

Up: [08 Appendices](README.md). Prev: [Appendix A](app_a_sugar_cheat_sheet.md). Next: [Appendix C](app_c_external_references/00_appendix_c_external_references.md).

The rationale cards inline in the sections (`Bn.m`) and the bug-class cards of the conformance suite ([cards/CARDS.md](../cards/CARDS.md)) each carry an evidence line. This appendix lists the cards whose evidence is not a mined commit or a firsthand incident, so a reader weighs them accordingly.

Rule. A card is rationale, not a rule: the rule it motivates stands on its mechanism (the failure the construct makes unwritable, shown by the card's naive and correct spellings) and is enforced by the conformance case of its code, whatever the card's evidence grade. A card without a mined commit says so in its evidence line, in the form "(no mined commit; rule from <section>)", and is kept; no rule is weakened or removed for lack of mined evidence. Why: the frequency of a bug class in public history is not what makes a rule sound, and cutting a sound check because nobody has yet committed a fix for it in a public repository would trade a provable guarantee for a sampling artifact.

## B.1 Cards with no mined commit

- B4.3 (RIOT@26b3583a "avoid the use of bitfield in periph" is title-only and shows the practice, not a bug); B5.2; B14.1; B16.4; B17.3 (AVR `TEMP` form); B20.3; B22.2; B22.4; B34.2-B34.4, B34.6; B35.1; B36.1.
- Pessimistic-default and evidence-discipline cards, each header saying so: B2.6, B3.9, B4.5, B7.5, B10.7, B10.8, B12.10-B12.13, B16.7-B16.10, B19.7, B19.8, B20.11-B20.15, B21.17-B21.20, B23.6, B23.7, B24.2, B25.4, B27.2, B27.3, B28.1, B28.2.
- Symbolic engine, simulator and scenarios, transforms and the family literal rule: B11.6, B34.7-B34.20, B36.2-B36.8.

## B.2 Partial evidence

- B16.2 (the evidence shows the pull-ups, not the rise time); B22.1 (the evidence shows the overrun, not the double start).
- Citations marked **[partial]** resolve but do not show the card's mechanism: B12.8 (hubris@c4bfc5f), B17.1 (linux@b7719c575d), B21.1 (embassy@64b177ca), B21.7 (klipper@1302514, ArduPilot@efdad1fca). Each of these cards keeps at least one supporting citation or is listed in B.1.

## B.3 Mechanism cards

Cards that say so in their header and cite no mined commit; the card shows a mechanism the construct closes, derived from a datasheet or the semantics: B3.8, B10.6, B13.8, B14.4, B16.6, B19.6, B20.8, B21.11, B21.12, B21.14, B21.15, B21.16.

## B.4 Cards whose evidence is a standard's rationale or an expert's writing

These are the "(mech.)" rows of Appendix D, not incidents: B2.2, B2.3, B2.4, B4.4, B5.3, B5.5, B10.2, B12.2, B12.6, B15.5, B18.2, B19.5, B20.1, B20.5, B21.5, B21.9, B25.2, B26.2, B29.1.

## B.5 The conformance suite's cards

Every bug-class card of [cards/CARDS.md](../cards/CARDS.md) Part A cites at least one mined commit (`[A] repo@commit`); each citation was checked on 2026-11-08 to resolve and to state the card's mechanism in its commit message (Appendix D.3, Appendix E.5). The Part B three-line cards (rule, refusing source, fix) carry no evidence line by format: they exist so that every code quartzite emits has a conformance case.

## B.6 Search keywords for adding evidence

For anyone adding mined evidence to the cards of B.1 to B.4 (no rule depends on the result): filter unstable, q15 coefficient, blew up, limit cycle, idle tone; Euler, discretize, dt; phase margin, anti-alias, oscillat after adding; windup, integrator saturate; stale, latency, end-to-end, age; dead time, shoot-through; setup, hold, SPI timing; cache, DMA, invalidate, stale buffer; double promotion, softfloat; rc register read twice, UDR, DR; fuse, option byte, bricked; torn write, power loss, CRC; version, migrate, settings layout; priority number, NVIC, syscall; reset cause, MCUSR, RCC_CSR. A commit added to a card is cited `[A] repo@commit (date: one line)`.
