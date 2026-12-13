### Q29204 extern_export_unreached
Status: current

Rule: `export "C" fn <f>` is listed by no foreign function's `calls(..)`; add it to the function that calls it (41.10a). Layer: quartzite stage 2 (THIR, typed: numerics, bounds, state roles).

Stub: emitted from v0.5 (Severity column); no v0 workspace can emit it. See [DEFECTS_gap2.md](../DEFECTS_gap2.md).
