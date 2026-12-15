# W8 front: claim items read and carried (ticket ~DJ88BTH)

Status: draft

<!-- frob:defer DOC007 because="a spec-review note, linked from no root page until the decision row lands" ticket=01M9WQFX6NAVXKP8JYYDJ88BTH -->

No new code was needed: R26324 eps_unaccounted, R26327 widening_unretirable, R26328 widening_zero,
R10201 syntax_unexpected, R20201 name_unresolved and Q07009 hardware_absent cover every refusal.

Judgement calls, for a decision row if Logan wants them normative:

- D7: `unmodelled`, `require`, `progress` and `variant` are named in the qz `unchecked` list when
  the program writes them (`qz/src/source.rs`), not in `UNCHECKED_SLICE_2` (pinned at 22 names).
  Observables are not resolved without a `Plant@1` carry; a term cited by `name = board.x.terms.t`
  only has its head checked against the board alias.
- R26327 is raised for `retire: never`, an authored `closed(derived)` and a `dyn` term retired by
  `bench(..)`. `param` and `delay` terms with `bench(..)` are accepted: the row says "plant, joint
  or dynamics term" and the kind of a plant term is not fixed by K34.
- R26328 is raised for `band(+-0u)` and `band(x..=x)`; "neither authored nor derivable" is not
  checked.
- The `window` clause: `iwdg_v1` fixture facts gained `WINR` (RM0440 Rev 9 35.4.5, reset 0x0FFF)
  and a `window` sequence; a block without that sequence gives Q07009. The block extent of IWDG
  grows to 0x4000_3014. Mid still ignores `window` (no proof of Q34309/Q33108 yet).
- A task-body `unmodelled` is read at body level only (an `if` arm gives R10201); its set is
  cited `quartzite:<program>.<task>.terms.<ident>`.
