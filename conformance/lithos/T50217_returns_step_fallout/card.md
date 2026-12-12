T50217 returns_step_fallout
11. Testing (a bench step failed on more than `policy { returns_fail_serials }` distinct `returned(..)` serials, default 3; report in `check`, error at `check --release`, naming the claim the step reads); emitter `kernel(ledger_join)`; waivable by a counted `assume(returns_step_fallout, ..)`; template: "step `<step>` failed on `<n>` returned serials (`<serials>`); it reads `<claim>`"
fix: "treat `<claim>` as a design finding: fix the design or the band, or site the counted waiver with a reason"
