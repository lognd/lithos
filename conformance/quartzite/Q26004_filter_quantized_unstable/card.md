### Q26004 filter_quantized_unstable
Status: current

Rule: filter unstable after coefficient quantization (34.3). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: needs a filter stable in float and unstable after quantization; the spec gives no coefficients that do this and the check re-runs the 34.4 certificate, whose numeric profile is not in the corpus. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
