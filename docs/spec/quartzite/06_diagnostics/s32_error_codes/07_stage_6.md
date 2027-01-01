# 32. Error codes -- stage 6

Status: current

**Stage 6.** Layer: stage 6, LIR (lowered width, frame and panic-site budgets). Columns and card letters: [00_intro_and_rules.md](00_intro_and_rules.md).

| Code | Message | Severity | Layer | Sec | Card |
|---|---|---|---|---|---|
| `Q64501 budget_estimate_exceeded` | `<region>`: estimate `<lo>..=<hi>` exceeds budget `<b>` (estimate, not a bound: grade `estimated`) | error (build only, stated budget only; N14-L501) | 6 LIR | 27.4, 21.3 | row |
| `Q65101 width_budget_exceeded_lowered` | lowered intermediate wider than the width budget | error | 6 LIR | 3.1, 27.1 | row |
| `Q68001 frame_budget_exceeded` | frame budget exceeded | error | 6 LIR | 24.3, 27.1 | row |
| `Q68201 panic_site_over_budget` | a `panic_sites` count (kind 1, `panic(c)`, unproved `unreachable`; 23.2) above `budget { panic_sites: n }`; premise sites are not counted (decision N14-L709) | error | 6 LIR | 23.2, 27.1 | row |
