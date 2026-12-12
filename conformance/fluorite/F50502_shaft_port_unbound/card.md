# F50502 shaft_port_unbound (fluorite)

Status: current

From [fluorite cards](../../../docs/spec/fluorite/cards/CARDS.md), `### F50502 shaft_port_unbound (fluorite)`.

Rule: An imported `drive_limit` row needs a pump whose `shaft:` names its port.

## Rationale card

**FL-C29 -- the drive limit nobody proves.** *(Design-review class; no mined commit.)*

Naive: a motor port limit published and never checked against the pump.
Fluorite, refused: an imported `drive_limit` row no pump binds -- `F50502 shaft_port_unbound`.
Fluorite, correct: `shaft: cuprite:esc_a@r1.motor_a.port` on the pump.
Why: the binding is a declared fact.
Case: `conformance/fluorite/F50502_shaft_port_unbound/`.
