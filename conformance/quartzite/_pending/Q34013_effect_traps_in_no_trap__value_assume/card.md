### Q34013 effect_traps_in_no_trap
Status: current

**Pending, not decided** (needs Logan: [open_questions.md](../../../../docs/notes/open_questions.md) B1 (N14-Q170 item 1, applied, awaiting confirmation; amends 33.3)). Kept under `_pending/`, which the lint and the runner skip; move it to `conformance/quartzite/` (merging with any stub of the same name) once the question is ruled.

Rule: traps in no_trap code (33.3, 23.2, 3.1). Layer: quartzite stage 3.

Refusing source (`refuse/src/main.qz`):
```quartzite
no_trap fn narrow(x: u16) -> u8 {
    let y = x.assume(int<0..=255>, because: "conformance fixture: callers pass a byte", expires: "2099-12-31");
    return y.to(u8, .sat);
}
```
Expected: `Q34013 effect_traps_in_no_trap` at `src/main.qz:2:13`.

Fix (`accept/`): drop the value waiver; saturate instead.

Why this source: Under N14-Q170 item 1 the value waiver `x.assume(T, ..)` lowers to a run-time check, a kind-1 panic site with `traps` (3.1, 23.2), refused in `no_trap` code. The old 33.3 reading admitted it. If Logan reverses item 1, this refuse source is accepted and the case is dropped.

Source authored from the defining section (ticket ~C2NSS8F); nothing here has been run.
