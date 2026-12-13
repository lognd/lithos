### Q27201 decision_adc_rails_missing
Status: current

Rule: adc rails undecided (12.2, 27.5). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: the CARDS prelude reads sensors without `rails` and is meant to be accepted, so rails are decided by the sense chain facts (C53706 list); the case needs a chain without `rails`, which the fixture does not give. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
