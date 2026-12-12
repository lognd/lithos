Status: current

**CU-C7 -- the TVS that was sized for ESD.** *([B] TI SNOAA13 (a 0.5 Ohm source may drive about 1000 A; no mined commit).)*

Naive: a 400 W TVS on a 24 V input because it clamps at the right voltage; a load dump pushes hundreds of amps through it.
Cuprite, refused: `part tvs: fx_tvs_small` (a 5 A clamp) against `load_dump_5b` -- `C53803 clamp_sizing`.
Cuprite, correct: a part whose peak-pulse rating covers `(U_s - V_clamp)/R_i` at the event duration.
Why: the event record carries its source impedance and duration, so the current is computed, not guessed.
Case: `conformance/cuprite/C53803_clamp_sizing/`.
