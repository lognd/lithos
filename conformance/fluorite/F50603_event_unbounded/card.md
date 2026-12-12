# F50603 event_unbounded (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50603 event_unbounded (fluorite)`.

Rule: Each failed hypothesis (single-phase aside) of an event no trace supplies is `F50603 event_unbounded` (report, fluorite 3.8); here a column element lacks `passage`.

## Rationale card

**FL-C10 -- the check valve that slammed after the pump trip.** *([B] US NRC Generic Letter 96-06 (1996): water hammer and two-phase flow in cooling-water systems after a pump trip.)*

Naive: a pump-trip transient analysed for the upsurge only; the reverse flow that follows slams the discharge check valve.
Fluorite, refused: a pump trip with no trip trace -- `F50603 event_unbounded` (report, hypothesis `no reverse flow`).
Fluorite, correct: 8.4's trip trace, which prices the seat of `cv1` from its `closure` band (3.8).
Why: no v0 law bounds the reverse flow after a trip; the gap is printed until a trace closes it.
Case: `conformance/fluorite/F50603_event_unbounded/`.
