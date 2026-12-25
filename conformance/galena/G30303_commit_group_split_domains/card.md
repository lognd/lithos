# A5. `G30303 commit_group_split_domains`

Status: current

From [galena cards](../../../docs/spec/galena/cards/CARDS.md), `### A5. `G30303 commit_group_split_domains``.

- Bug class: An atomic register group whose fields commit in two clock domains.
- Evidence: (no mined commit; rule from 6.8, Commit holds, group row, and CANON K25).
- Naive galena (`refuse/src/main.gln`):
```galena
module gains(bus: Apb3, step_done: event<sys>, cap_evt: event<cap> at cap) on sys side controller {
    regmap regs on bus {
        kp: fixed<i16, frac: 12> rw commit at step_done group g1;
        ki: fixed<i16, frac: 12> rw commit at cap_evt group g1;   // same group, other event and domain
    }
}
```
- Fixtures: the fabric fixture (`sys`, `cap`).
- Expected: `G30303 commit_group_split_domains`, layer galena stage 3 (commit groups), emitter `galena`, at `src/main.gln:4:9`.
- Correct galena (`accept/src/main.gln`):
```galena
module gains(bus: Apb3, step_done: event<sys>, cap_evt: event<cap> at cap) on sys side controller {
    regmap regs on bus {
        kp: fixed<i16, frac: 12> rw commit at step_done group g1;
        ki: fixed<i16, frac: 12> rw commit at step_done group g1;
    }
}
```
- Why better: A group is atomic only if one event edge loads it; two domains would reintroduce the torn multi-word update the group exists to prevent.
