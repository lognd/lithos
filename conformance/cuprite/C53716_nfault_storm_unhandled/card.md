Status: current

**CU-C5 -- the retrying short that became an interrupt storm.** *([B] TI DRV8323 datasheet SLVSDJ3D table 8-7 p48 (retry modes; no mined commit).)*

Naive: OCP set to automatic retry with nFAULT on an edge interrupt; a stuck short re-trips every retry period and the interrupt starves the control loop.
Cuprite, refused: retry mode with no storm class on the nFAULT input -- `C53716 nfault_storm_unhandled`.
Cuprite, correct: a storm class on the input (mask and escalate), or latched mode with a declared recovery.
Why: the interrupt rate follows from a datasheet row and a register value, both known before the board powers up.
Case: `conformance/cuprite/C53716_nfault_storm_unhandled/`.
