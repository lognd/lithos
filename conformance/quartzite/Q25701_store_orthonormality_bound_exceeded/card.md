### Q25701 store_orthonormality_bound_exceeded
Status: current

Rule: store exceeds an orthonormality or error bound (quartzite 14.3). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): needs the accumulated orthonormality error of a rot3 store over a loop; no printed numbers fix a source that exceeds `rot3.err_bound: 8ulp` (14.3; D18). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
