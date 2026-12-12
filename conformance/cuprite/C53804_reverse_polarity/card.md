Status: current

**CU-C8 -- the reversed battery lead.** *([B] TI SNOAA13 (reverse battery; no mined commit).)*

Naive: no reverse protection because the connector is keyed; a bench supply wired backwards destroys the bus capacitors through the FET body diodes.
Cuprite, refused: a `reverse` event with no blocking element -- `C53804 reverse_polarity`.
Cuprite, correct: a reverse-blocking FET or diode in the input path.
Why: the event is part of the case space, so the negative bus is a case, not an assumption.
Case: `conformance/cuprite/C53804_reverse_polarity/`.
