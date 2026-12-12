# Ticket ~4WFE9R6: 89FYZG0 follow-ups (quartzite pulls, qz flash debug kinds, galena iCE40 kit)

Status: current

Source: the follow-ups list of [89FYZG0 ROWS.md](../89FYZG0/ROWS.md#follow-ups-outside-this-ticket-no-id-assigned).
Only the quartzite items on pulls and `qz flash` debug kinds and the galena iCE40 kit item are applied here.
No compiler exists, so no case was run.

## Decision rows (DECISIONS.md)

- N14-Q165 ([DECISIONS.md](../../spec/DECISIONS.md#nov14-quartzite-decisions-n14-q)): `gpio.in_pu` / `gpio.in_pd` pins arrive as `Input` with the pull written in S4. Clearing the pull is `Q27002 pin_pull_cleared` (quartzite 5.1, s32 stage 2).
- N14-Q166 (same section): `qz flash` drives `.swd` and `.jtag` only. `.isp`, `.updi` and `none(..)` are refused by `M00127 flash_port_unsupported` (lithos 10.1).
- GA-37 ([DECISIONS.md](../../spec/DECISIONS.md#galena-galena-decision-index-ga-n-l2)): adds the kit `galena:kit.lattice.ice40up@0` and the kit fact `parts`. A board part outside the kit's `parts` is `G90101 target_cannot_honor` note `part_family` (galena 6.7 kit table column, 6.13, 6.15 new section, 6.16). Q56 and R3-D8 are marked as amended.

## CODES rows

- New: `Q27002 pin_pull_cleared` (v0, stage 2), `M00127 flash_port_unsupported` (v0, cli, exit class 1).
- Changed meaning: `G90101 target_cannot_honor` gains the note `part_family` (6.13).

## Cases

- `conformance/quartzite/Q27002_pin_pull_cleared/` (full). It uses the new board variant `esc_a_btn`, defined in the quartzite CARDS conventions.
- `conformance/galena/G90101_target_cannot_honor__part_family/` (full; galena CARDS A84b).
- `conformance/lithos/M00127_flash_port_unsupported/` (stub, like `M00114 flash_failed`).

## Not done, follow-ups

- The iCE40 tool facts were not read in the tool source: the PCF clock-line form, the handling of unconstrained IO, and the Yosys init-inversion pass. 6.15 says each must be shown by a conformance design before `@0` ships.
- There is no iCE40 board fixture (`kit.lattice.ice40up_brk@1`), so the iCE40 `G90105 constraint_unsupported` drive/io_standard rule has no case.
- Still open from 89FYZG0: `gpio.any` taking any `af` row, a program over a board with no `boot`, and the bench `flash` step (lithos 11.6) for `.isp`/`.updi`. The other galena gap rows also remain: on-die oscillators, `SB_RGBA_DRV`, SPRAM.
- `esc_a_btn` names no concrete `mcu` pin. The cuprite 7.19 owner should pick one from the `unused` line.
