### Q26412 control_producer_inline
Status: current

Rule: producer (lqr, lqe, invariant_set) called as a const fn, not derived (34.0). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: needs a `plant` and `diag(..)` for `std.control.lqr`; a hand plant raises `Q26309 model_hand_plant_unlinked` too. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
