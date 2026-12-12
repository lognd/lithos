# Quartzite corpus defects, gap batch 3

Status: current

Spec problems found while writing the cases of the last third of the missing quartzite codes
(`Q34401` to `Q98002`) and the non-quartzite missing codes (`C50303`, `C53111` to `C53114`,
`C53306`, `C53504`, `H50403`, `T50403`), ticket ~JZ3FRDQ. Cases are written from the spec, not
repaired; each item needs a spec or fixture decision. Items 1 and 2 of [DEFECTS.md](DEFECTS.md)
(prelude names, board and part fixtures) apply to every full case here.

1. `Q51008 reg_reserved_encoding` (quartzite 17.3, B17.2): the card calls
   `usart1.ucsr1c.write(..reset, umsel: 0b11)` reserved. On the ATmega USART1 (ATmega32U4
   datasheet, UCSR1C) `UMSEL1 = 0b11` is Master SPI (MSPIM) and `0b10` is the reserved encoding.
   The case stays a stub until the card names `0b10` (or another part).
2. `Q37214 decision_during_settle_missing` (quartzite 12.6, B12.11): the naive source runs
   `sample(imu)`, the message names `bme280` (an environment sensor, not an IMU). Which part has the
   `async` settle is not determined; the case stays a stub.
3. Tier of a case: 11.11 and 10.2 give the runner's manifest (`[<product>] version = "0"`) but no
   way for a case to select a later product tier. Every `v0.5` or `v1` row (here 25 quartzite rows,
   e.g. `Q34432 tick_policy_cannot_release`, `Q48511 unauthenticated_update`, and cuprite
   `C53111 series_pin_placed_twice` to `C53114 bus_signal_redeclared`) therefore cannot have a full
   case a v0 toolchain runs: it would print `C10001 construct_outside_tier` (or the quartzite tier
   code) instead. Needed: a stanza key or a manifest key for the tier under test.
4. `Q45904 dispatch_second_read` (6.2, B6.3) vs `Q25901 dispatch_else_if_chain` (stage 2): the
   card's refusing form `if .ht in dma.status() { .. } else if .tc in dma.status() { .. }` is also an
   else-if chain over flags. `Q25901` is stated for one snapshot `f`; whether it also fires on two
   reads (and so stops the build at stage 2 before `Q45904` at stage 4) is not stated. The case
   expects `Q45904` alone.
5. Flag dispatch cases (`Q45901` to `Q45909`): the enabled mask of a DMA channel (which of HT, TC, TE
   are enabled) is written in no take of 6.x or 22.2, yet `Q45901` and `Q45903` depend on it. The
   cases assume HT and TC enabled, TE not (the fix-it of the `Q45901` message dispatches `.ht` and
   `.tc` only).
6. `Q34706 task_on_error_missing` (20.5): the spec requires `alive_on_error` on a leaf's run line
   that can fail (`Q37208`) and `on_error` on any such run line (`Q34706`), but does not say whether
   `alive_on_error` is legal on a run line with no `on_error`. The case writes it in both workspaces
   so that only `on_error` differs.
7. Witness fields: the quartzite stage tables (`s32_error_codes/`) give a message per code but no
   witness field names, so every full case here has `witness = {}`.
8. `Q84420 runtime_ledger_escape` is a compiler defect (kind `defect`), but 11.11 lists no inject
   fault name for it; its stub has no `inject`.
