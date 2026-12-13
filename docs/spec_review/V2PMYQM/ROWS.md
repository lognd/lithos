# Ticket ~V2PMYQM: quartzite r2 audit findings (vet, newbie) and XH6SC52 open items

Status: current

Sources: the r2 audits `vet_quartzite.md` and `newbie_quartzite.md` (session scratchpad, not in
the repo) and the open rows of [XH6SC52](../XH6SC52/ROWS.md). Scope: `docs/spec/quartzite` only.
DECISIONS.md and CODES.md were not edited; no code was added, removed or re-tiered. Each finding
was checked against the spec text before it was changed. "needs Logan" = an owner choice; it is
proposed here and not applied.

## Proposed decision row (to be numbered at merge; next free was N14-Q170 when written)

Quartzite r2 audit rulings. (1) The value waiver `x.assume(T, ..)` lowers to a check in every
variant: a kind-1 panic site with `traps`, refused in `no_trap` code. The fact waivers
`assume(<slug>, ..)` lower to nothing and give the engine no value fact (33.3, 3.1, 23.2).
(2) Kind-1 and software kind-2 fault sites branch to the context's fault entry; no exception
instruction (23.2). (3) The panic prologue writes no stack up to its last break write (23.5).
(4) An elided `x.read()`/`x.write(v)` is one single-copy-atomic access with the lock's
compiler-barrier semantics, one core only (21.1). (5) The armed 64-bit `now()` read algorithm
(13). (6) `ts` has unit `s` (34.1). (7) A packed field in a byte layout follows the enclosing
byte order (4). (9) Arrays are written `[N]T` (14) everywhere: 34.7's `x: [Q; N]` becomes `x: [N]Q`; a sweep of `docs/spec/quartzite` found no other `[T; N]` (the Q264xx cases were fixed by ~FHZWYR5). (8) The ring half is not exclusive in hardware: stated as a cost (19, 30.1).
Rationale: each removes a contradiction or a claim the hardware does not meet. No new code.
Reversal: (1) if Logan wants `x.assume` admitted in `no_trap` code, it must then give the engine
no fact. (6) if lithos 4.3 makes `ts` a `s/Sa` kind, every `ts: 1ms` example changes.

## vet_quartzite.md

| Finding | Verified | Outcome | Where |
|---|---|---|---|
| S1-1 `assume` both unchecked (33.3) and a checked panic source (23.2) | yes: 33.3 vs 23.2 item 1, 20.0, App E | fixed in the safe direction: `x.assume(T)` is a check and a kind-1 site, refused in `no_trap`; `assume(<slug>)` lowers to nothing and gives no value fact. No example used `x.assume` in `no_trap` code. Logan should confirm the change to 33.3. | 3.1, 23.2, 33.3 |
| S1-2 DMA ring half held by the consumer is not exclusive; lap detected only at take | yes: 19 ring bullet, 30.1 stream guarantee | partly fixed: 19 and 30.1 now say the engine does not wait, a held half can be torn, and `Overrun` is only seen at the take. Stated as a cost. Enforcement needs Logan: either (a) `r.release(h) -> void!Overrun`, must-use, which taints values read from the slice until it succeeds, or (b) an RTA obligation (taker's `R + J` below the half period minus position jitter, slice not live across a wait) with a new code `Q4xxxx ring_hold_exceeds_half_period`. Recommend (b) with (a) as the run-time backstop. | 19, 30.1 |
| S1-3 stack-guard hit: exception entry on the overflowed stack, LOCKUP, prologue never runs | yes: 24.3 mechanisms 1-3, 23.5 case (a) | partly fixed: the prologue up to its last break write writes no stack (23.5). Needs Logan (K37 coupling, new facet facts): (1) the fault entry switches SP to a dedicated fault stack, or the guard sits below a reserve of the extended frame plus the prologue entry, with the 24.3 bound checked against `stack - guard - reserve`; (2) a part whose facet offers LOCKUP-to-break makes the route mandatory under CU-B2 row 1; (3) until then the K37 proof routes the stack-guard site through case (b) or (c). | 23.5, 24.3 |
| S2-1 elided lock is a "plain" access, which LKMM lets the compiler tear or re-read | yes: 21.1, 41.5 (b) | fixed: one single-copy-atomic access with the lock's compiler-barrier semantics, one core only (31.1.31 makes multi-core v1); 41.5 (b) says the methods are not marked operations | 21.1, 41.5 |
| S2-2 lost update in `x.write(f(x.read()))` | yes: no code covers it | partly: 21.1 now says the pair is two locks and shows `lock x { x = f(x); }`. The check needs a new code: needs Logan (`Q341xx shared_rmw_split`, stage 3: `x.write(e)` with `e` data-dependent on `x.read()` in one release, outside one lock, with another writer of `x`) | 21.1 |
| S2-3 `panic_sites: 0` unreachable on a real part | yes: 23.2 counts unbound vectors, stack guard, monitor | needs Logan: count the premise-failure detection sites (unbound vector, stack guard, monitor expiry, `.noreturn_returned`, `.drain_overrun`) apart from program-chosen sites, and keep `panic_sites` for kind 1, `fault(c)` and unproved `unreachable`. This also clears gap1 D13. | 23.2 |
| S2-4 `Q34123 error_dropped_on_return` refuses section 1 | yes: s01 `monitor`, `thermo`, `on_rx` have the row's shape | needs Logan (policy; also open in XH6SC52 gap2 D4). Recommend narrowing the row to `orelse {}`, a silent fall-through, so the reference program stays accepted. | s32 stage 3 row |
| S2-5 64-bit extension under `armed`: read algorithm and masking limit unstated | yes: 13, 20.4 | fixed: the keep-alive read `base + ((cnt - c0) mod 2^w)` and the per-wrap pending-flag read are stated; both are exact when the armed row meets its deadline, which the RTA checks (`Q34501 rta_deadline_miss`) | 13 |
| S2-6 software trap inside a `lock` may escalate under BASEPRI | yes: 23.2 has no lowering | fixed: kind-1 and software kind-2 sites branch to the context's fault entry, with no `SVC`/`UDF`/`BKPT` | 23.2 |
| S2-7 hold card vs precedence | no: already fixed by XH6SC52 (card uses the timed form) | no change | 21.6 |
| S2-8 loop code vs `spins` effect code | no: already fixed by XH6SC52 (21.3 C6 sentence) | no change | 21.3 |
| S3-1 "noexcept cannot fail observably" | yes | fixed: no program-visible failure path; kind 2 and 3 faults still end the context | 15.1 |
| S3-2 byte order of a packed field inside a byte layout | yes | fixed: it follows the enclosing layout's `be`/`le` | 4 |
| S3-3 `ts` unit `s/Sa` vs fix-it `ts: 1/fs` (gap1 D8, first half) | yes: every example writes `ts: 1ms` | fixed: `ts` has unit `s` | 34.1 |
| S3-4 Q51008 card `umsel` | no: already `0b10` | no change | 17.3 |
| S3-5 B12.11 message names `bme280` | no: already `imu (bno055)` | no change | 12.6 |
| S3-6 local modules have codes but no section (gap2 D2) | yes | needs Logan: language design (16.1) | -- |
| S3-7 tier of a `cores: 2` image not in one place | no: 31.1.31 says multi-core firmware is v1 | no change; 21.1 now cites 31.1.31 | 21.1 |

## newbie_quartzite.md

| Finding | Verified | Outcome | Where |
|---|---|---|---|
| 1 no raw byte transmit | yes: `Usart<Tx>` has only `print`; interpolation has no char format | needs Logan (new std API): `tx.write(b: u8)` and `tx.write_all(buf: &[]u8)`, `waits`, same queue as `print`; state what `{v}` prints per type | 19.1, app A |
| 2 no echo example | yes | blocked by item 1; see "Examples" below | -- |
| 3 no `SatFace` for one PWM channel | yes: only `std.pwm3` returns `Saturating<T>` | needs Logan: a `max:` clamp and `Saturating<Pwm>` face on one channel, and whether `aw: clamp` still needs `sat` | 5, 34.0 |
| 4 no controller-output to duty conversion | yes: `duty` takes `pct<u16>`; a dimensionless ratio to `pct` is not stated | needs Logan: state that `(v / v_supply).to(pct<u16>, .round, .sat)` is legal (or spell another form) | 5.1a, 3.1 |
| 5 34.5 contradicts section 5 | yes: `Pwm<V>`, `motor.set` undefined; untaken `board.tim1.ch1`; undeclared consts | partly: 34.5 now says it is a fragment, names what is not shown, and that the voltage write is not spelled (items 3, 4). The narrowing of `-(k * x)` into a `sat` var was not verified. A complete PID needs items 3 and 4. | 34.5 |
| 6 frame `.n8_1` | yes | fixed: `.8n1` | 28 |
| 7 B17.5 "correct" line is refused by Q25802 | yes | fixed: `orelse return` added | 17.3 |
| 8 `rxd.take()` type per part; `Rx` layout not printed | half: `layout Rx` is printed in 20.2 | fixed: s01's comment says its USART is `ORE keeps_data` | 1 |
| 9 no minimal board, build and flash page | yes | open (editorial, larger): needs a cuprite minimal board and a first-ten-minutes page | -- |
| 10 G.0 uses constructs before they are explained | yes | open (editorial): per-line gloss of G.0c | app G |
| 11 how to pick budgets and stack ranges | yes | open (editorial) | app G |
| 12 handle methods scattered | yes | open (editorial): one method table in app A | app A |
| 13 `PidCfg` units opaque | yes | open: needs a degC-to-pct example, blocked by items 3 and 4 | 34.0 |
| 14 app A PID row cites 34.5 | yes | fixed: cites 34.0 | app A |
| 15 34.5 indentation | yes | fixed | 34.5 |

## Examples requested by the newbie audit (blink, UART echo, PID)

- Blink: already complete in app G.0 (G.0a to G.0c). Nothing added.
- UART echo: not added. Missing: a byte transmit on `Usart<Tx>` (item 1). With it the program is
  take, split, `interrupt fn on_rx` pushing to a `shared queue<u8, N>`, and a background task
  that pops and writes.
- PID: not added. Missing: a saturating face on one PWM channel (item 3) and a voltage or ratio
  to `pct<u16>` conversion (item 4). Also not printed: a `d_filter` other than `.identity`
  (item 13).

## Coordinator item: array spelling

| Finding | Verified | Outcome | Where |
|---|---|---|---|
| 34.7 writes `[Q; N]`, 14 defines `[N]T` | yes; sweep of quartzite `*.md` for `[X; Y]` found only this one | fixed: `x: [N]Q` (row item 9) | 34.7 |

## XH6SC52 open items

| Item | Outcome |
|---|---|
| gap3 5 DMA enabled mask | policy (6.x/22.2 language choice): not taken |
| gap3 7 witness columns | policy (32 owner design): not taken |
| gap1 D4, D5; gap2 D9, D10 fixtures, workspace, preludes | not taken: conformance fixtures; `conformance/quartzite/**` was leased by ~FHZWYR5, so this ticket's scope excludes it |
| gap1 D8 `ts` unit | fixed (S3-3 above). Second half (no const `tf` coefficients spelled) is gap2 D8, a 34.3 design item: not taken |
| gap1 D18 `rot3` error loop | open: needs a numerics-owned example (14); not written here |
| gap2 D2 local modules | policy (S3-6) |
| gap2 D4 `Q34123` | policy (S2-4) |
| gap2 D6 wait-liveness cards per code | open: cards not written |
| gap2 D8 `sections([..])` element form | policy (34.3 design) |

## Gates

`python -I tools/gates.py docs/spec --conformance conformance`: codes_lint, codes_index,
link_check, ascii_check, keywords_check rc=0; conformance_lint rc=1
`differential_required_missing: 7`, the same as before this ticket. Bare cites 438, unchanged.
The strict PEG grammar gate does not exist (tools/README.md), so the changed fences were not
parsed.
