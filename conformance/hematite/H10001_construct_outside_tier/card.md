# H10001 construct_outside_tier (hematite)

Status: current

From [hematite cards](../../../docs/spec/hematite/cards/CARDS.md), `### H10001 construct_outside_tier (hematite)`.

Rule: A v0.5 or later construct (section 16.1: here `part g: Instrument`, section 10.3) in a workspace that pins hematite v0 is refused at stage 1 (parse, tier gate), never ignored (decision Q153); the accept workspace is the same assembly without it.

Bug class: a tool that silently skips a construct it does not implement reports a green run for a design whose instrument, and every band it would widen, was never read. Evidence: (no mined commit; rule from section 0.4, section 16 and decision Q153).
