### Q25251 horizon_short
Status: current

Rule: counter, timer or `Instant` width wraps inside `budget { mission: d }` (quartzite 27.1). Layer: quartzite stage 2 (THIR, typed).

Stub (`status = "stub"` in expect.toml): the objects whose width is checked against `budget { mission: d }` (counter, timer, `Instant`) are named but the width of the prelude tick `Instant` and of a program counter type are not fixed, so no source is known to wrap (27.1, 13; D12). Spec problems: [DEFECTS_gap1.md](../DEFECTS_gap1.md).
