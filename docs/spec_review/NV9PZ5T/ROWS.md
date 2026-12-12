# Ticket ~NV9PZ5T: quartzite corpus gap 1 spec defects (triage of DEFECTS_gap1 D1-D18)

Status: current

Source: [conformance/quartzite/DEFECTS_gap1.md](../../../conformance/quartzite/DEFECTS_gap1.md).
The decision rows are N14-Q167 (case format) and N14-Q168 (language spellings), in
[DECISIONS.md](../../spec/DECISIONS.md#nov14-quartzite-decisions-n14-q). No compiler exists, so no case was run.
The stubs that each fixed item unblocks are not rewritten here. They belong to the quartzite corpus tickets.

| # | Status | Where |
|---|---|---|
| D1 | fixed: the prelude omits `runtime` and `unused pins:` when `main.qz` writes them, and `# prelude: no unused` drops the line (N14-Q167) | quartzite CARDS, Prelude |
| D2 | fixed: case slot `refuse/profile/` and `accept/profile/` (`.qzp`/`.qzf` replace a shipped file; `.qzpatch` applies over one) (N14-Q167) | CARDS Case layout; lithos 11.11 |
| D3 | fixed in the spec: board variant `esc_a_io` (button, LED, USART, I2C + level-irq part, drv SPI nets, CAN, LSE, a `no_connect` pin). The fixture file under `_fixtures/` that names the pins is still to be written. | CARDS Board variants; 11.11 |
| D4 | open: needs a minimal `.lart` body, a named producer and an accepted-report fixture (27.6 owner) | -- |
| D5 | open: needs a complete minimal `--release` workspace printed (26, 27.2, 28 owners) | -- |
| D6 | open: `.locked(level: n)` and `provision { lock: after bench }` have no grammar; the provisioning surface is v0.5 (Q23), so the codes may be mis-tiered | -- |
| D7 | open: the retired spellings `assume_access(k, ..)` and `assume_timing` need their refusing form printed (2.4 owner) | -- |
| D8 | open: the unit of `ts` (`s/Sa` vs `s`) and a const `tf` coefficient spelling need a 34.1 ruling | -- |
| D9 | open: the full retired `watchdog .. check_in [..]` form is not printed | -- |
| D10 | fixed: a `Wall`/`WallDelta` type in a v0 program is `Q20001 tier_type_feature_not_in_tier` (N14-Q168) | 13.1; s32 stage 2; CODES |
| D11 | fixed: `migrate(from: n) { .. }` is a layout-body clause (N14-Q168) | 25 |
| D12 | fixed: an `Instant` has its clock counter's width; the prelude `tim6` tick is 16-bit, so it is narrow (N14-Q168) | 13.1 |
| D13 | fixed: `# prelude: no budget_timer` (N14-Q167) | CARDS Prelude |
| D14 | fixed: `unsafe transmute<T>(x)` (N14-Q168) | 4.1 |
| D15 | fixed: a mechanical angle is a `rot2` with no kind (N14-Q168) | 14.3 |
| D16 | open, partly eased: needs a non-chain ADC sensor on a board. `esc_a_io` could gain one, but that needs the cuprite 7.19 owner. | -- |
| D17 | fixed: the budget of `until` is the calling context's run-line budget less the rest of its release (N14-Q168) | 15.6 |
| D18 | open: needs a printed loop that breaks `rot3.err_bound` (14 owner) | -- |
